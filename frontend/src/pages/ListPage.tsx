import { useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { EntryActionList } from "../components/EntryActionList";
import { EntryForm } from "../components/EntryForm";
import { ErrorBanner } from "../components/ErrorBanner";
import { GameCard } from "../components/GameCard";
import { ListHeader } from "../components/ListHeader";
import { ListOverview } from "../components/ListOverview";
import { OverviewButton } from "../components/OverviewButton";
import { Modal } from "../components/Modal";
import { SearchBox } from "../components/SearchBox";
import { SectionTitle } from "../components/SectionTitle";
import { Spinner } from "../components/Spinner";
import { Toast } from "../components/Toast";
import { UndoToast } from "../components/UndoToast";
import { useEntries } from "../hooks/useEntries";
import { useEntryActions } from "../hooks/useEntryActions";
import { useEntryForm } from "../hooks/useEntryForm";
import { useGameCards } from "../hooks/useGameCards";
import { useGameSearch } from "../hooks/useGameSearch";
import { useReorderAnimation } from "../hooks/useReorderAnimation";
import { useScrollToGame } from "../hooks/useScrollToGame";
import { useShareLink } from "../hooks/useShareLink";
import { useTheme } from "../hooks/useTheme";
import { toNewManualEntry } from "../lib/entryDraft";
import { gameAnchorId } from "../lib/gameCard";
import { inviteLink } from "../lib/links";
import type { GameCardModel, List, Member } from "../types";
import { SettingsPage, type SettingsActions } from "./SettingsPage";

interface Props {
  token: string;
  list: List;
  members: Member[];
  member: Member;
  onSwitchMember: () => void;
  onGoHome: () => void;
  settings: SettingsActions;
}

export function ListPage({
  token,
  list,
  members,
  member,
  onSwitchMember,
  onGoHome,
  settings,
}: Props) {
  const [settingsOpen, setSettingsOpen] = useState(false);
  const { theme, step: stepTheme } = useTheme();
  const games = useEntries(token, member.id);
  const search = useGameSearch(token);
  const { share, copied } = useShareLink(inviteLink(token), list.name);
  const { open, played, listedIds } = useGameCards(games.entries, members, member.id);
  const create = useEntryForm((draft) => games.addManual(toNewManualEntry(draft)), search.reset);
  const actions = useEntryActions(games);
  const scrollToGame = useScrollToGame();
  const reorderRef = useReorderAnimation([...open, ...played].map((game) => game.id));
  const [overviewOpen, setOverviewOpen] = useState(false);
  const hasToast = games.actionError !== null || actions.removed !== null;

  const renderCard = (game: GameCardModel) => (
    // scroll-mt keeps the card clear of the sticky header when scrolled to.
    <li key={game.id} ref={reorderRef(game.id)} id={gameAnchorId(game.id)} className="scroll-mt-36">
      <GameCard
        game={game}
        onVote={(value) => void games.setVote(game.id, value)}
        onToggleOwned={() => void games.toggleOwned(game.id)}
        onOpenActions={() => actions.openMenu(game.id)}
      />
    </li>
  );

  return (
    <>
      <ListHeader
        listName={list.name}
        onGoHome={onGoHome}
        memberName={member.name}
        onSwitchMember={onSwitchMember}
        onShare={() => void share()}
        copied={copied}
        onOpenSettings={() => setSettingsOpen(true)}
        theme={theme}
        onStepTheme={stepTheme}
      >
        <SearchBox
          query={search.query}
          onQueryChange={search.setQuery}
          open={search.open}
          onOpenChange={search.setOpen}
          onClear={search.reset}
          results={search.results}
          loading={search.loading}
          error={search.error}
          listedIds={listedIds}
          addingId={games.addingId}
          onSelect={(game) => {
            void games.addGame(game.external_id).then((added) => {
              if (added) search.reset();
            });
          }}
          onCreateManual={() => create.open({ title: search.query.trim() })}
        />
      </ListHeader>

      {/* Large screens: the list plus an overview beside it. */}
      <div className="mx-auto max-w-2xl px-4 pt-4 pb-24 lg:grid lg:max-w-5xl lg:grid-cols-[minmax(0,1fr)_18rem] lg:items-start lg:gap-8">
        <main className="flex min-w-0 flex-col gap-3">
          {games.entries === null ? (
            games.loadError ? (
              <ErrorBanner message={games.loadError} />
            ) : (
              <div className="grid place-items-center py-16 text-subtle">
                <Spinner className="size-6" />
              </div>
            )
          ) : games.entries.length === 0 ? (
            <EmptyState onCreateManual={() => create.open()} />
          ) : (
            <>
              {/* No scroll anchoring on the cards: the view stays put when the clicked card moves. */}
              <ul className="flex flex-col gap-3 [overflow-anchor:none]">{open.map(renderCard)}</ul>
              {played.length > 0 && (
                <>
                  <SectionTitle>Already played</SectionTitle>
                  <ul className="flex flex-col gap-3 [overflow-anchor:none]">
                    {played.map(renderCard)}
                  </ul>
                </>
              )}
            </>
          )}

          {games.entries !== null && games.loadError && (
            <p className="text-center text-xs text-subtle">Update failed – retrying shortly.</p>
          )}
        </main>

        {games.entries !== null && games.entries.length > 0 && (
          <aside className="sticky top-32 hidden max-h-[calc(100dvh-9.5rem)] overflow-y-auto rounded-2xl lg:block">
            <ListOverview open={open} played={played} onSelect={scrollToGame} />
          </aside>
        )}
      </div>

      {/* Smaller screens: the overview behind a floating button, out of the toasts' way. */}
      {games.entries !== null && games.entries.length > 0 && !hasToast && (
        <OverviewButton onClick={() => setOverviewOpen(true)} />
      )}
      <Modal open={overviewOpen} title="Overview" onClose={() => setOverviewOpen(false)}>
        <ListOverview
          open={open}
          played={played}
          framed={false}
          onSelect={(id) => {
            setOverviewOpen(false);
            // Once the dialog is gone, so focus returning to the button does not interfere.
            requestAnimationFrame(() => scrollToGame(id));
          }}
        />
      </Modal>

      <Modal
        open={actions.target !== null}
        title={actions.target?.title ?? ""}
        onClose={actions.closeMenu}
      >
        <EntryActionList
          isManual={actions.target?.provider === null}
          played={actions.target?.played_at != null}
          onEdit={actions.edit}
          onTogglePlayed={actions.togglePlayed}
          onRemove={() => void actions.remove()}
        />
      </Modal>

      <Modal open={create.isOpen} title="Custom entry" onClose={create.close}>
        <EntryForm
          draft={create.draft}
          onChange={create.setField}
          coverPreview={create.coverPreview}
          intro="For games that aren't on Steam, or variants like “Minecraft with modpack X”. Custom entries have no price."
          submitLabel="Add"
          error={create.error}
          submitting={create.submitting}
          canSubmit={create.canSubmit}
          onSubmit={(e) => void create.submit(e)}
          onCancel={create.close}
        />
      </Modal>

      <Modal
        open={actions.form.isOpen}
        title={actions.noteOnly ? "Edit note" : "Edit entry"}
        onClose={actions.form.close}
      >
        <EntryForm
          draft={actions.form.draft}
          onChange={actions.form.setField}
          coverPreview={actions.form.coverPreview}
          noteOnly={actions.noteOnly}
          submitLabel="Save"
          error={actions.form.error}
          submitting={actions.form.submitting}
          canSubmit={actions.form.canSubmit}
          onSubmit={(e) => void actions.form.submit(e)}
          onCancel={actions.form.close}
        />
      </Modal>

      <Modal open={settingsOpen} title="Settings" onClose={() => setSettingsOpen(false)} wide>
        {/* Mounted only while open, so removed games are fresh each time. */}
        {settingsOpen && (
          <SettingsPage
            token={token}
            list={list}
            members={members}
            memberId={member.id}
            {...settings}
            onGamesChanged={() => void games.reload()}
          />
        )}
      </Modal>

      {games.actionError ? (
        <Toast message={games.actionError} onDismiss={games.dismissError} />
      ) : (
        actions.removed && (
          <UndoToast
            message={`“${actions.removed.title}” removed`}
            onUndo={actions.undoRemove}
            onDismiss={actions.dismissRemoved}
          />
        )
      )}
    </>
  );
}
