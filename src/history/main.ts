import "../styles/app.css";
import { mount } from "svelte";
import History from "./History.svelte";
import { installPress } from "../lib/press";
import { installTips } from "../lib/tip";

installPress();
installTips();
export default mount(History, { target: document.getElementById("app")! });
