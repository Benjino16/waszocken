import { useRoute } from "./hooks/useRoute";
import { ListScreen } from "./pages/ListScreen";
import { StartPage } from "./pages/StartPage";
import { UnknownListPage } from "./pages/UnknownListPage";

export function App() {
  const { route, openList, openStoredList, goHome } = useRoute();
  switch (route.page) {
    case "list":
      // Keyed so that switching lists starts with fresh state.
      return <ListScreen key={route.token} token={route.token} onGoHome={goHome} />;
    case "unknown-list":
      return <UnknownListPage onGoHome={goHome} />;
    case "home":
      return <StartPage onOpenList={openList} onOpenStoredList={openStoredList} />;
  }
}
