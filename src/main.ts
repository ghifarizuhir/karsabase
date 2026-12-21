import "@fontsource-variable/plus-jakarta-sans";
import "@fontsource-variable/jetbrains-mono";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { applyThemeToDocument } from "$lib/settings.svelte";

applyThemeToDocument();

const app = mount(App, {
  target: document.getElementById("app")!,
});

export default app;
