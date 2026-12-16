import type { CreatedList, List, ListChanges } from "../types";
import { request } from "./client";

export function createList(name: string, region: string): Promise<CreatedList> {
  return request("/lists", { method: "POST", body: { name, region } });
}

/** Changing the region makes the backend fetch prices anew. */
export function updateList(token: string, changes: ListChanges): Promise<List> {
  return request("/list", { method: "PATCH", token, body: changes });
}

export function getList(token: string, signal?: AbortSignal): Promise<List> {
  return request("/list", { token, signal });
}
