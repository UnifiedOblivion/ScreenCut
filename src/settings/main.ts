import "../styles/app.css";
import { mount } from "svelte";
import Settings from "./Settings.svelte";
import { installPress } from "../lib/press";
import { installTips } from "../lib/tip";

installPress();
installTips();
export default mount(Settings, { target: document.getElementById("app")! });
