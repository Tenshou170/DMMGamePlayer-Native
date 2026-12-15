import { formatApiError } from "../../src/lib/api";
import { locale, locales, setLocale, t, type Locale } from "../../src/lib/i18n.svelte";
import { notificationConfigLabel } from "../../src/lib/notification-config-label";

function requiredElement<T extends Element>(selector: string): T {
  const element = document.querySelector<T>(selector);
  if (!element) throw new Error(`Missing locale smoke test element: ${selector}`);
  return element;
}

const language = requiredElement<HTMLSelectElement>("#locale");
const authError = requiredElement<HTMLParagraphElement>("#auth-error");
const httpError = requiredElement<HTMLParagraphElement>("#http-error");
const maintenance = requiredElement<HTMLParagraphElement>("#maintenance-error");
const localError = requiredElement<HTMLParagraphElement>("#local-error");
const notificationLabel = requiredElement<HTMLParagraphElement>("#notification-label");
const unknownNotificationLabel = requiredElement<HTMLParagraphElement>(
  "#unknown-notification-label"
);

for (const entry of locales) {
  const option = document.createElement("option");
  option.value = entry.code;
  option.textContent = t(entry.label);
  language.append(option);
}

function renderErrors() {
  language.value = locale();
  authError.textContent = formatApiError({ kind: "notLoggedIn", endpoint: "session" });
  httpError.textContent = formatApiError({
    kind: "http",
    endpoint: "/v5/mygames",
    status: 503,
  });
  maintenance.textContent = formatApiError({
    kind: "maintenance",
    endpoint: "/v5/mygames",
  });
  localError.textContent = formatApiError(
    JSON.stringify({
      localError: {
        key: "could_not_open_the_folder",
        vars: { detail: "/tmp/test-game" },
      },
    })
  );
  notificationLabel.textContent = notificationConfigLabel("release", "API Japanese label", t);
  unknownNotificationLabel.textContent = notificationConfigLabel(
    "future-genre",
    "API fallback label",
    t
  );
}

language.addEventListener("change", () => {
  setLocale(language.value as Locale);
  renderErrors();
});

renderErrors();
