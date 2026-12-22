import { blockedDomain } from "../blocked/domain";

test("reads and trims the domain", () => {
  expect(blockedDomain("?domain=www.adult.example")).toBe("www.adult.example");
  expect(blockedDomain("?domain=%3Cb%3Ex%3C%2Fb%3E")).toBe("<b>x</b>");
  expect(blockedDomain("")).toBe("");
  expect(blockedDomain("?domain=" + "a".repeat(400)).length).toBe(253);
});
