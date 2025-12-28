import { getLocaleFromNavigator, init, register } from "svelte-i18n";

register("de", () => import("./de.json"));
register("en", () => import("./en.json"));
register("es", () => import("./es.json"));
register("fr", () => import("./fr.json"));
register("ja", () => import("./ja.json"));
register("ko", () => import("./ko.json"));
register("ru", () => import("./ru.json"));
register("zh-hans", () => import("./zh-hans.json"));
register("zh-hant", () => import("./zh-hant.json"));

init({
    fallbackLocale: "en",
    initialLocale: getLocaleFromNavigator(),
});
