import { onMessage, send } from "../shared/bridge";
import { setupBlocked } from "./blocked";
import { startPage } from "../shared/l10n";

startPage("blocked-title");

const page = setupBlocked(document.getElementById("root")!, send, location.search);
onMessage((msg) => page.receive(msg));
