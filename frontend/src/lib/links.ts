// URLs of the app:
//
//   /l#<token>    Invite link. The token sits in the fragment, so it is never
//                 sent to the server or written to proxy logs. On opening, the
//                 app stores it and replaces the URL with the list's local path.
//   /l/<localId>  A list this browser knows. The local id is random and
//                 useless elsewhere, so the address bar never shows the token.
//   /             Start page.

import type { AppLocation } from "../types";

const LIST_PATH = "/l";

export function inviteLink(token: string): string {
  return `${window.location.origin}${LIST_PATH}#${token}`;
}

export function listPath(localId: string): string {
  return `${LIST_PATH}/${localId}`;
}

export function parseLocation(location: Location): AppLocation {
  const path = location.pathname.replace(/\/+$/, "");
  if (path === LIST_PATH) {
    const token = location.hash.slice(1).trim();
    return token ? { kind: "invite", token } : { kind: "home" };
  }
  const localId = path.startsWith(`${LIST_PATH}/`) ? path.slice(LIST_PATH.length + 1) : "";
  return localId && !localId.includes("/") ? { kind: "list", localId } : { kind: "home" };
}
