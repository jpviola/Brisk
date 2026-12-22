import { blockedDomain } from "./domain";

document.getElementById("domain")!.textContent = blockedDomain(location.search);
