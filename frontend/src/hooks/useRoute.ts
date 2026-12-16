import { useCallback, useEffect, useState } from "react";
import { listPath, parseLocation } from "../lib/links";
import { findList, rememberList, touchList } from "../lib/storage";
import type { Route } from "../types";

/** Resolves the current URL. An invite link is stored and swapped for the list's local path. */
function resolve(): Route {
  const location = parseLocation(window.location);
  switch (location.kind) {
    case "invite": {
      const localId = rememberList(location.token);
      touchList(localId);
      // Removes the token from the address bar and the history entry.
      window.history.replaceState(null, "", listPath(localId));
      return { page: "list", token: location.token };
    }
    case "list": {
      const stored = findList(location.localId);
      if (stored) touchList(location.localId);
      return stored ? { page: "list", token: stored.token } : { page: "unknown-list" };
    }
    case "home":
      return { page: "home" };
  }
}

/** Minimal routing: the start page, or a list. */
export function useRoute() {
  const [route, setRoute] = useState(resolve);

  useEffect(() => {
    // hashchange: an invite link pasted into the address bar of an open tab.
    const sync = () => setRoute(resolve());
    window.addEventListener("hashchange", sync);
    window.addEventListener("popstate", sync);
    return () => {
      window.removeEventListener("hashchange", sync);
      window.removeEventListener("popstate", sync);
    };
  }, []);

  const openList = useCallback((token: string) => {
    const localId = rememberList(token);
    touchList(localId);
    window.history.pushState(null, "", listPath(localId));
    setRoute({ page: "list", token });
  }, []);

  /** Opens a list from "Your lists". */
  const openStoredList = useCallback((localId: string) => {
    window.history.pushState(null, "", listPath(localId));
    setRoute(resolve());
  }, []);

  const goHome = useCallback(() => {
    window.history.pushState(null, "", "/");
    setRoute({ page: "home" });
  }, []);

  return { route, openList, openStoredList, goHome };
}
