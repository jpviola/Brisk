import { send, onMessage } from "../shared/bridge";
import { setupNewtab } from "./newtab";

const page = setupNewtab(document.getElementById("root")!, send);
onMessage((msg) => {
  if (msg.type === "mostVisited") page.mostVisited(msg.items, msg.showToolsHint);
});
send({ type: "newtabReady" });
