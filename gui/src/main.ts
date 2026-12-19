// Общие стили
import "./css/main.scss";

// Стили приложения
import "./css/styles.scss";

// deploy app
import App from "./App.svelte";
const app = new App({
  target: document.getElementById("app"),
});

export default app;