// The language comes first, so every other module can use it from its first line.
import { speak } from "./text.js";

speak().finally(() => import("./app.js"));
