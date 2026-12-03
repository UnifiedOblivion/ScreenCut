import "../styles/app.css";
import { mount } from "svelte";
import Editor from "./Editor.svelte";
import { installPress } from "../lib/press";
import { installTips } from "../lib/tip";

installPress();
installTips();
export default mount(Editor, { target: document.getElementById("app")! });
