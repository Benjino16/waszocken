//! Steam Store responses and how they map to provider types. Pure functions,
//! so they can be tested against recorded responses.

use std::collections::HashMap;

use anyhow::Context;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    domain::price::{Price, PriceAmount},
    provider::{GameDetails, GameSummary},
};

const ASSET_BASE_URL: &str = "https://shared.akamai.steamstatic.com/store_item_assets/";
/// `StoreItem.type` of games in the IStore* services.
const STORE_ITEM_TYPE_GAME: i64 = 0;

/// Steam app ids are plain numbers. Checked before they go into a URL, so
/// e.g. a comma cannot smuggle extra ids into a batch request.
pub fn is_app_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 10 && value.bytes().all(|b| b.is_ascii_digit())
}

pub fn store_url(app_id: &str) -> String {
    format!("https://store.steampowered.com/app/{app_id}/")
}

#[derive(Deserialize)]
struct StoreItemsResponse {
    response: StoreItems,
}

#[derive(Deserialize)]
struct StoreItems {
    #[serde(default)]
    store_items: Vec<StoreItem>,
}

#[derive(Deserialize)]
struct StoreItem {
    appid: Option<u64>,
    name: Option<String>,
    #[serde(rename = "type")]
    item_type: Option<i64>,
    visible: Option<bool>,
    is_free: Option<bool>,
    assets: Option<Assets>,
}

impl StoreItem {
    fn is_visible_game(&self) -> bool {
        self.item_type == Some(STORE_ITEM_TYPE_GAME) && self.visible != Some(false)
    }
}

#[derive(Deserialize)]
struct Assets {
    asset_url_format: Option<String>,
    small_capsule: Option<String>,
    header: Option<String>,
    /// Wide artwork without logo, the background of the game in the Steam
    /// library. Not every game has one.
    library_hero: Option<String>,
}

impl Assets {
    fn url(&self, file: Option<&String>) -> Option<String> {
        let format = self.asset_url_format.as_ref()?;
        Some(format!(
            "{ASSET_BASE_URL}{}",
            format.replace("${FILENAME}", file?)
        ))
    }
}

/// `IStoreQueryService/SearchSuggestions`. The request already filters for
/// games; the item type is checked again in case Steam ignores the filter.
pub fn parse_search(body: &str) -> anyhow::Result<Vec<GameSummary>> {
    let response: StoreItemsResponse =
        serde_json::from_str(body).context("unexpected search response")?;
    Ok(response
        .response
        .store_items
        .into_iter()
        .filter(StoreItem::is_visible_game)
        .filter_map(|item| {
            let cover_url = item.assets.as_ref().and_then(|assets| {
                assets
                    .url(assets.small_capsule.as_ref())
                    .or_else(|| assets.url(assets.header.as_ref()))
            });
            Some(GameSummary {
                external_id: item.appid?.to_string(),
                title: item.name?,
                cover_url,
            })
        })
        .collect())
}

/// `IStoreBrowseService/GetItems`: whether each app is free to play.
pub fn parse_free(body: &str) -> anyhow::Result<HashMap<String, bool>> {
    let response: StoreItemsResponse =
        serde_json::from_str(body).context("unexpected store items response")?;
    Ok(response
        .response
        .store_items
        .into_iter()
        .filter_map(|item| Some((item.appid?.to_string(), item.is_free.unwrap_or(false))))
        .collect())
}

/// `appdetails` responds with `{"<appid>": {"success": bool, "data": ...}}`,
/// where `data` is an object, or an empty array if the filter matched nothing.
fn app_data<'a>(response: &'a Value, app_id: &str) -> Option<&'a Value> {
    let app = response.get(app_id)?;
    if app.get("success")?.as_bool()? {
        app.get("data")
    } else {
        None
    }
}

/// `IStoreBrowseService/GetItems` with assets, for one app. Only visible
/// games count; DLCs, soundtracks, demos etc. are treated as unknown, as are
/// apps Steam does not know (`appid` 0 in the response).
pub fn parse_details(body: &str, app_id: &str) -> anyhow::Result<Option<GameDetails>> {
    let response: StoreItemsResponse =
        serde_json::from_str(body).context("unexpected store items response")?;
    let Some(item) = response
        .response
        .store_items
        .into_iter()
        .find(|item| item.appid.is_some_and(|id| id.to_string() == app_id))
    else {
        return Ok(None);
    };
    if !item.is_visible_game() {
        return Ok(None);
    }
    let Some(title) = item.name.filter(|name| !name.is_empty()) else {
        return Ok(None);
    };
    let assets = item.assets.as_ref();
    Ok(Some(GameDetails {
        external_id: app_id.to_owned(),
        title,
        cover_url: assets.and_then(|a| a.url(a.header.as_ref())),
        banner_url: assets.and_then(|a| a.url(a.library_hero.as_ref())),
        link_url: Some(store_url(app_id)),
    }))
}

/// `appdetails?filters=price_overview` for several apps. Apps without a price
/// map to `None`: they are either free or not purchasable, which this
/// endpoint cannot tell apart (see `parse_free`). Apps Steam does not know or
/// does not sell in the region map to `Unavailable`.
pub fn parse_prices(body: &str) -> anyhow::Result<HashMap<String, Option<Price>>> {
    let response: Value = serde_json::from_str(body).context("unexpected price response")?;
    let apps = response.as_object().context("unexpected price response")?;
    Ok(apps
        .keys()
        .map(|app_id| {
            let price = match app_data(&response, app_id) {
                None => Some(Price::Unavailable),
                Some(data) => data.get("price_overview").map(parse_price_overview),
            };
            (app_id.clone(), price)
        })
        .collect())
}

fn parse_price_overview(overview: &Value) -> Price {
    let field = |name: &str| overview.get(name).and_then(Value::as_i64);
    let amount = (|| {
        Some(PriceAmount {
            currency: overview.get("currency")?.as_str()?.to_owned(),
            final_cents: field("final")?,
            initial_cents: field("initial")?,
            discount_percent: field("discount_percent").unwrap_or(0),
        })
    })();
    amount.map_or(Price::Unavailable, Price::Available)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Based on real responses (December 2026), trimmed. The non-game item in
    // SEARCH is made up to check the type filter.
    const SEARCH: &str = r#"{"response":{"metadata":{"total_matching_records":2,"start":0,"count":2},
        "ids":[{"appid":892970},{"appid":1620250}],
        "store_items":[
          {"item_type":0,"id":892970,"success":1,"visible":true,"name":"Valheim","appid":892970,"type":0,
           "assets":{"asset_url_format":"steam/apps/892970/${FILENAME}?t=1791544831",
                     "small_capsule":"cc45/capsule_231x87.jpg","header":"df65/header.jpg"}},
          {"item_type":0,"id":1620250,"success":1,"visible":true,"name":"Valheim Soundtrack","appid":1620250,"type":11}
        ]}}"#;

    // Valheim, the Valheim soundtrack and an unknown app.
    const DETAILS: &str = r#"{"response":{"store_items":[
        {"item_type":0,"id":892970,"success":1,"visible":true,"name":"Valheim","appid":892970,"type":0,
         "assets":{"asset_url_format":"steam/apps/892970/${FILENAME}?t=1791544831",
                   "header":"df65/header.jpg","library_hero":"54c4/library_hero.jpg"}},
        {"item_type":0,"id":1620250,"success":1,"visible":true,"name":"Valheim Soundtrack","appid":1620250,"type":11,
         "assets":{"asset_url_format":"steam/apps/1620250/${FILENAME}","header":"header.jpg"}},
        {"item_type":0,"id":999999999,"success":15,"visible":false,"name":"","appid":0}]}}"#;

    const PRICES: &str = r#"{
        "892970":{"success":true,"data":{"price_overview":{"currency":"EUR","initial":2999,"final":2999,
            "discount_percent":0,"initial_formatted":"","final_formatted":"29,99€"}}},
        "1149460":{"success":true,"data":{"price_overview":{"currency":"EUR","initial":3699,"final":369,
            "discount_percent":90,"initial_formatted":"36,99€","final_formatted":"3,69€"}}},
        "1172470":{"success":true,"data":[]},
        "1":{"success":false}}"#;

    const GET_ITEMS: &str = r#"{"response":{"store_items":[
        {"item_type":0,"id":1172470,"success":1,"visible":true,"name":"Apex Legends™","appid":1172470,"type":0,"is_free":true},
        {"item_type":0,"id":2873210,"success":1,"visible":true,"name":"Unreleased","appid":2873210,"type":0}]}}"#;

    #[test]
    fn search_keeps_games_only() {
        assert_eq!(
            parse_search(SEARCH).unwrap(),
            [GameSummary {
                external_id: "892970".into(),
                title: "Valheim".into(),
                cover_url: Some(
                    "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/892970/cc45/capsule_231x87.jpg?t=1791544831"
                        .into()
                ),
            }]
        );
        assert!(
            parse_search(r#"{"response":{}}"#).unwrap().is_empty(),
            "no results"
        );
    }

    #[test]
    fn details_accept_games_only() {
        let details = parse_details(DETAILS, "892970").unwrap().unwrap();
        assert_eq!(details.title, "Valheim");
        assert_eq!(
            details.link_url.as_deref(),
            Some("https://store.steampowered.com/app/892970/")
        );
        assert_eq!(
            details.cover_url.as_deref(),
            Some(
                "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/892970/df65/header.jpg?t=1791544831"
            )
        );
        assert_eq!(
            details.banner_url.as_deref(),
            Some(
                "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/892970/54c4/library_hero.jpg?t=1791544831"
            )
        );

        assert_eq!(
            parse_details(DETAILS, "1620250").unwrap(),
            None,
            "soundtrack"
        );
        assert_eq!(
            parse_details(DETAILS, "999999999").unwrap(),
            None,
            "unknown"
        );
        assert!(parse_details("<html>", "892970").is_err());
    }

    #[test]
    fn prices_include_discounts_and_flag_missing_ones() {
        let prices = parse_prices(PRICES).unwrap();
        assert_eq!(
            prices["892970"],
            Some(Price::Available(PriceAmount {
                currency: "EUR".into(),
                final_cents: 2999,
                initial_cents: 2999,
                discount_percent: 0,
            }))
        );
        assert_eq!(
            prices["1149460"],
            Some(Price::Available(PriceAmount {
                currency: "EUR".into(),
                final_cents: 369,
                initial_cents: 3699,
                discount_percent: 90,
            }))
        );
        // Free or not purchasable: needs a second look.
        assert_eq!(prices["1172470"], None);
        assert_eq!(prices["1"], Some(Price::Unavailable));
    }

    #[test]
    fn free_flag_defaults_to_false() {
        let free = parse_free(GET_ITEMS).unwrap();
        assert!(free["1172470"]);
        assert!(!free["2873210"]);
    }

    #[test]
    fn unexpected_responses_are_errors() {
        assert!(parse_prices("[]").is_err());
        assert!(parse_search("<html>").is_err());
    }

    #[test]
    fn app_ids_are_numeric() {
        assert!(is_app_id("892970"));
        assert!(!is_app_id(""));
        assert!(!is_app_id("1,2"));
        assert!(!is_app_id("abc"));
    }
}
