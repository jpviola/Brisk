import { blockedDomain } from "./domain";
import { speedB } from "../shared/logo";

document.querySelector(".blocked")!.prepend(speedB(48));
document.getElementById("domain")!.textContent = blockedDomain(location.search);
