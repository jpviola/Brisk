import { onMessage, send } from "../shared/bridge";
import { setupBlocked } from "./blocked";

const page = setupBlocked(document.getElementById("root")!, send, location.search);
onMessage((msg) => page.receive(msg));
