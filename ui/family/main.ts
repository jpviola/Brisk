import { onMessage, send } from "../shared/bridge";
import { setupFamily } from "./family";

const page = setupFamily(document.getElementById("root")!, send);
onMessage((msg) => page.receive(msg));
