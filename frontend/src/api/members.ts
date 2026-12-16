import type { Member } from "../types";
import { request } from "./client";

export function listMembers(token: string, signal?: AbortSignal): Promise<Member[]> {
  return request("/list/members", { token, signal });
}

export function createMember(token: string, name: string): Promise<Member> {
  return request("/list/members", { method: "POST", token, body: { name } });
}

export function renameMember(token: string, memberId: number, name: string): Promise<Member> {
  return request(`/list/members/${memberId}`, { method: "PATCH", token, body: { name } });
}

/** Also deletes the member's votes and ownerships; added games stay. */
export function removeMember(token: string, memberId: number): Promise<void> {
  return request(`/list/members/${memberId}`, { method: "DELETE", token });
}
