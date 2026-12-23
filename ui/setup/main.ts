import { onMessage, send } from "../shared/bridge";
import { setupSetup } from "./setup";

const portable = new URLSearchParams(location.search).has("portable");
const page = setupSetup(document.getElementById("root")!, send, portable);
onMessage((msg) => page.receive(msg));
