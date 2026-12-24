import { send, onMessage } from "../shared/bridge";
import { setupNewtab } from "./newtab";
import { startPage } from "../shared/l10n";

startPage("topbar-new-tab");

const page = setupNewtab(document.getElementById("root")!, send);
onMessage((msg) => {
  if (msg.type === "mostVisited") page.mostVisited(msg.items, msg.showToolsHint);
});
send({ type: "newtabReady" });
