import "./styles/tokens.css";
import "./styles/typography.css";
import "./styles/motion.css";

import { mount } from "svelte";

import App from "./App.svelte";
import { initSettings } from "./lib/settings.svelte";

initSettings();

const app = mount(App, { target: document.getElementById("app")! });

export default app;
