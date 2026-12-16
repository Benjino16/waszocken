import type { EntryView, GameCardModel, Member, VoteGroup, VoteValue } from "../types";
import { formatDate } from "./format";

/** Order of the vote groups on a card. */
const VOTE_ORDER: VoteValue[] = [2, 1, -1];
const SELF = "You";

/** DOM id of a game's card, for scrolling to it from the overview. */
export function gameAnchorId(id: number): string {
  return `game-${id}`;
}

export function toGameCard(entry: EntryView, members: Member[], memberId: number): GameCardModel {
  const names = new Map(members.map((m) => [m.id, m.name]));
  const ownerNames = entry.owners.flatMap((id) => names.get(id) ?? []);
  return {
    id: entry.id,
    title: entry.title,
    backgroundUrl: entry.banner_url ?? entry.cover_url,
    linkUrl: entry.link_url,
    note: entry.note,
    addedByLabel: addedByLabel(entry.added_by, names, memberId),
    score: entry.score,
    price: entry.price,
    memberCount: members.length,
    ownerNames,
    allOwn: members.length > 0 && members.every((m) => entry.owners.includes(m.id)),
    owned: entry.owners.includes(memberId),
    myVote: entry.votes.find((v) => v.member_id === memberId)?.value ?? null,
    voteGroups: voteGroups(entry, members, memberId),
    votesFrozen: entry.played_at !== null,
    playedLabel: entry.played_at ? `Played on ${formatDate(entry.played_at)}` : null,
  };
}

function addedByLabel(
  addedBy: number | null,
  names: Map<number, string>,
  memberId: number,
): string {
  // The backend clears added_by when the member is removed (UC-9).
  if (addedBy === null) return "Added by a former member";
  if (addedBy === memberId) return "Added by you";
  // Unknown until the next member refresh, e.g. someone who just joined.
  return `Added by ${names.get(addedBy) ?? "a new member"}`;
}

function voteGroups(entry: EntryView, members: Member[], memberId: number): VoteGroup[] {
  // Members are sorted by name (backend), so groups are too; "You" goes first.
  const voters = [...members].sort((a, b) => Number(b.id === memberId) - Number(a.id === memberId));
  return VOTE_ORDER.map((value) => ({
    value,
    names: voters
      .filter((m) => entry.votes.some((v) => v.member_id === m.id && v.value === value))
      .map((m) => (m.id === memberId ? SELF : m.name)),
  })).filter((group) => group.names.length > 0);
}
