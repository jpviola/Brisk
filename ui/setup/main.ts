import { onMessage, send } from "../shared/bridge";
import { setupSetup } from "./setup";

const page = setupSetup(document.getElementById("root")!, send);
onMessage((msg) => page.receive(msg));
