import { onMessage, send } from "../shared/bridge";
import { startPage } from "../shared/l10n";
import { setupSetup } from "./setup";

startPage("setup-title");
const portable = new URLSearchParams(location.search).has("portable");
const page = setupSetup(document.getElementById("root")!, send, portable);
onMessage((msg) => page.receive(msg));
