import { icon } from "./art.js";
import { games } from "./classic.js";
import { $ } from "./ui.js";

const entries = {
  ...games,
  hearthstone: { title: "Hearthstone", suit: "♦", description: "Compare plays and run deck matchups" },
};
const groups = {
  "Classic cards": Object.keys(games),
  "Collectible cards": ["hearthstone"],
};

export function chooseGame(active, loaded, change) {
  const normalize = (s) => s.trim().toLowerCase().replaceAll("-", " ");
  function filter() {
    const term = normalize($("search").value);
    $("game-list").innerHTML = Object.entries(groups)
      .map(([group, ids]) => {
        const choices = ids
          .map((id) => {
            const { title, suit, description } = entries[id];
            if (!normalize([title, description, group].join(" ")).includes(term)) return "";
            const status = id === "hearthstone" ? (loaded ? `Build ${loaded}` : "Local file") : "";
            return `<button data-game="${id}" aria-current="${id === active}" aria-label="${title}">
          <span class="game-symbol ${"♥♦".includes(suit) ? "red" : "black"}">${suit}︎</span>
          <span><b>${title}</b><small>${description}</small></span>
          ${status ? `<small class="status">${status}</small>` : ""}
          ${icon(id === active ? "check" : "arrow")}</button>`;
          })
          .join("");
        return choices ? `<h3 class="eyebrow">${group}</h3>${choices}` : "";
      })
      .join("");
    $("no-games").hidden = !!$("game-list").childElementCount;
    for (const b of $("game-list").querySelectorAll("button"))
      b.onclick = () => {
        $("catalog").close();
        change(b.dataset.game);
      };
  }
  $("search").value = "";
  $("search").oninput = filter;
  $("search").onkeydown = (event) => {
    const first = $("game-list").querySelector("button");
    if (event.key === "Enter" || event.key === "ArrowDown") {
      event.preventDefault();
      if (event.key === "Enter") first?.click();
      else first?.focus();
    }
  };
  filter();
  $("catalog").showModal();
  $("search").focus();
}
