import { createPinPad } from "../shared/pinpad";

function pad() {
  const got: string[] = [];
  const el = createPinPad((pin) => got.push(pin));
  document.body.append(el);
  const input = el.querySelector<HTMLInputElement>("input.pin")!;
  const submit = el.querySelector<HTMLButtonElement>("button.submit")!;
  const type = (text: string) => {
    input.value = text;
    input.dispatchEvent(new Event("input"));
  };
  return { el, got, input, submit, type };
}

test("ignores non digits", () => {
  const { input, type, el } = pad();
  type("1a2-3 4");
  expect(input.value).toBe("1234");
  expect(input.getAttribute("autocomplete")).toBe("off");
  expect(input.type).toBe("password");
  el.querySelector<HTMLButtonElement>('button.digit[data-digit="7"]')!.click();
  expect(input.value).toBe("12347");
});

test("submit disabled under 4 digits", () => {
  const { submit, type } = pad();
  type("123");
  expect(submit.disabled).toBe(true);
  type("1234");
  expect(submit.disabled).toBe(false);
});

test("caps at 6 digits", () => {
  const { input, type, el } = pad();
  type("12345678");
  expect(input.value).toBe("123456");
  el.querySelector<HTMLButtonElement>('button.digit[data-digit="9"]')!.click();
  expect(input.value).toBe("123456");
});

test("submits entered pin", () => {
  const { got, type, el } = pad();
  type("4321");
  el.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(got).toEqual(["4321"]);
  type("12");
  el.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(got).toEqual(["4321"]);
});

afterEach(() => {
  delete document.documentElement.dataset.room;
});

test("room_pinpad_takes_8_to_12_digits", () => {
  document.documentElement.dataset.room = "managed";
  const { input, submit, type, el } = pad();
  type("1234567");
  expect(submit.disabled).toBe(true);
  type("12345678");
  expect(submit.disabled).toBe(false);
  type("1234567890123");
  expect(input.value).toBe("123456789012");
  expect(input.maxLength).toBe(12);
  expect(el.querySelector(".pin-hint")!.textContent).toBe("8 to 12 digits");
});

test("home pinpad keeps 4 to 6 digits and shows no hint", () => {
  const { input, submit, type, el } = pad();
  type("1234");
  expect(submit.disabled).toBe(false);
  type("1234567");
  expect(input.value).toBe("123456");
  expect(el.querySelector(".pin-hint")).toBeNull();
});
