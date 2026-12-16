// Mirrors the JSON shapes of the Rust backend (backend/src/domain, backend/src/api).
// Timestamps are RFC 3339 strings, money is integer cents.

export interface List {
  name: string;
  /** ISO 3166-1 alpha-2, e.g. "DE". */
  region: string;
  created_at: string;
}

/** A list this browser has opened, for "Your lists". */
export interface SavedList {
  localId: string;
  /** null until the list has been loaded once. */
  name: string | null;
  /** E.g. "Opened 16 Dec 2026". */
  openedLabel: string;
}

/** What a URL points to (see lib/links.ts). */
export type AppLocation =
  | { kind: "home" }
  | { kind: "invite"; token: string }
  | { kind: "list"; localId: string };

/** What the app shows. */
export type Route = { page: "home" } | { page: "list"; token: string } | { page: "unknown-list" };

/** Color theme in effect. */
export type Theme = "light" | "dark";

/** The switcher's state: following the system, or a picked theme. */
export interface ThemeState {
  mode: "system" | Theme;
  /** What is shown, also while following the system. */
  theme: Theme;
}

/** Absent fields are kept. */
export interface ListChanges {
  name?: string;
  region?: string;
}

export interface CreatedList {
  /** Shown once; the backend only stores its hash. */
  token: string;
  list: List;
}

export interface Member {
  id: number;
  name: string;
  created_at: string;
}

/** Dislike, Like, Super Like. Neutral is the absence of a vote. */
export type VoteValue = -1 | 1 | 2;

export interface Vote {
  member_id: number;
  value: VoteValue;
}

export interface PriceAmount {
  currency: string;
  final_cents: number;
  initial_cents: number;
  discount_percent: number;
}

/** Price of a provider game in the list's region. */
export type Price =
  | { status: "loading" }
  | { status: "unavailable" }
  | { status: "free" }
  | ({ status: "available" } & PriceAmount);

/** A game on a list: from a provider (provider + external_id) or manual. */
export interface Entry {
  id: number;
  provider: string | null;
  external_id: string | null;
  title: string;
  cover_url: string | null;
  /** Wide background without title (Steam's library hero); provider games only. */
  banner_url: string | null;
  link_url: string | null;
  note: string | null;
  /** null once the member has been removed. */
  added_by: number | null;
  added_at: string;
  played_at: string | null;
  removed_at: string | null;
}

/** An entry as shown in the list, already scored and sorted by the backend. */
export interface EntryView extends Entry {
  votes: Vote[];
  /** Ids of members who own the game. */
  owners: number[];
  score: number;
  /** null for manual entries. */
  price: Price | null;
}

/** A game that is not at the provider, or a variant like "Minecraft mit Modpack X". */
export interface NewManualEntry {
  title: string;
  /** http(s) only; blank means none. */
  cover_url: string | null;
  link_url: string | null;
  note: string | null;
}

/** Partial update: absent fields are kept, null clears optional ones. */
export interface EntryChanges {
  title?: string;
  cover_url?: string | null;
  link_url?: string | null;
  note?: string | null;
}

/** The manual entry form, as typed. */
export interface ManualEntryDraft {
  title: string;
  coverUrl: string;
  linkUrl: string;
  note: string;
}

/** A search hit from the game provider. */
export interface GameSummary {
  external_id: string;
  title: string;
  cover_url: string | null;
}

export interface VoteGroup {
  value: VoteValue;
  /** The current member is listed first, as "You". */
  names: string[];
}

/** Everything a game card shows, derived from an entry for one member. */
export interface GameCardModel {
  id: number;
  title: string;
  /** Background of the card: the banner, or the cover if there is none. */
  backgroundUrl: string | null;
  linkUrl: string | null;
  note: string | null;
  /** E.g. "Added by Anna", "Added by a former member". */
  addedByLabel: string;
  score: number;
  price: Price | null;
  memberCount: number;
  ownerNames: string[];
  allOwn: boolean;
  owned: boolean;
  myVote: VoteValue | null;
  /** Who voted how, strongest first; empty groups are left out. */
  voteGroups: VoteGroup[];
  /** Votes are frozen on played games (the backend answers 409). */
  votesFrozen: boolean;
  playedLabel: string | null;
}
