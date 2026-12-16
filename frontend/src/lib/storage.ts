// Per-browser memory of opened lists: their token, name and the chosen
// member. Each list gets a random local id, which is what the address bar
// shows instead of the token (see lib/links.ts).
//
// localStorage can be unavailable (private mode, blocked storage), so the
// store also lives in memory and the app keeps working for the session.

const KEY = "waszocken:lists";
const LOCAL_ID_BYTES = 4;

export interface StoredList {
  token: string;
  name?: string;
  memberId?: number;
  /** Unix milliseconds, for sorting "Your lists". */
  openedAt?: number;
}

/** By local id. */
type Store = Record<string, StoredList>;

let cache: Store | null = null;

function store(): Store {
  if (cache) return cache;
  try {
    const parsed = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Record<
      string,
      Partial<StoredList>
    >;
    // Entries from before local ids (keyed by token, without one) are dropped;
    // opening the invite link again brings the list back.
    cache = Object.fromEntries(
      Object.entries(parsed).filter(
        (entry): entry is [string, StoredList] => typeof entry[1].token === "string",
      ),
    );
  } catch {
    cache = {};
  }
  return cache;
}

function persist(): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(store()));
  } catch {
    // Kept in memory for this session only.
  }
}

function newLocalId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(LOCAL_ID_BYTES));
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

function idOf(token: string): string | undefined {
  return Object.keys(store()).find((id) => store()[id]?.token === token);
}

/** The list's local id, remembering the list if it is new. */
export function rememberList(token: string): string {
  const existing = idOf(token);
  if (existing) return existing;
  const id = newLocalId();
  store()[id] = { token };
  persist();
  return id;
}

/** Marks a list as just opened. */
export function touchList(localId: string): void {
  const list = store()[localId];
  if (!list) return;
  list.openedAt = Date.now();
  persist();
}

/** All lists this browser knows, most recently opened first. */
export function storedLists(): (StoredList & { localId: string })[] {
  return Object.entries(store())
    .map(([localId, list]) => ({ ...list, localId }))
    .sort((a, b) => (b.openedAt ?? 0) - (a.openedAt ?? 0));
}

/** Forgets a list on this browser; the list itself is not touched. */
export function forgetList(localId: string): void {
  // eslint-disable-next-line @typescript-eslint/no-dynamic-delete -- the store is a plain record keyed by id
  delete store()[localId];
  persist();
}

/** The stored list behind a local id, if this browser knows it. */
export function findList(localId: string): StoredList | null {
  return store()[localId] ?? null;
}

export function getStoredList(token: string): Partial<StoredList> {
  const id = idOf(token);
  return id ? (store()[id] ?? {}) : {};
}

export function updateStoredList(token: string, changes: Partial<Omit<StoredList, "token">>): void {
  const id = rememberList(token);
  const list = store()[id];
  if (!list) return; // rememberList has just stored it
  store()[id] = { ...list, ...changes };
  persist();
}
