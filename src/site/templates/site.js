// Extras only: every page works without this file.
for (const box of document.querySelectorAll("[data-copy]")) {
  if (!navigator.clipboard) break;
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = "Copy";
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(box.querySelector("code").textContent);
      button.textContent = "Copied";
    } catch {
      button.textContent = "Select the text to copy it";
    }
    setTimeout(() => (button.textContent = "Copy"), 2000);
  });
  const frame = document.createElement("div");
  frame.className = "copy";
  box.replaceWith(frame);
  frame.append(box, button);
}

const input = document.querySelector("#q");
if (input) {
  input.closest(".search").hidden = false;
  const chapters = [...document.querySelectorAll(".ch")].map((el) => ({
    el,
    list: el.querySelector("details"),
    title: el.querySelector(".to").textContent.toLowerCase(),
    items: [...el.querySelectorAll("[data-find]")].map((li) => ({
      li,
      text: `${li.textContent} ${li.dataset.find}`.toLowerCase().replaceAll("_", " "),
    })),
  }));
  const filter = () => {
    const words = input.value.toLowerCase().replaceAll("_", " ").split(/\s+/).filter(Boolean);
    let found = 0;
    for (const ch of chapters) {
      let shown = 0;
      for (const { li, text } of ch.items) {
        const hit = words.every((w) => text.includes(w) || ch.title.includes(w));
        li.hidden = !hit;
        shown += hit;
      }
      ch.el.hidden = shown === 0 && words.length > 0;
      ch.list.open = words.length > 0 && shown > 0;
      found += shown;
    }
    for (const band of document.querySelectorAll("#course .band")) {
      band.hidden = !band.querySelector(".ch:not([hidden])");
    }
    document.querySelector("#found").textContent = !words.length
      ? ""
      : found
        ? `${found} exercise${found === 1 ? "" : "s"}`
        : "Nothing found. Try a shorter word, such as \"trait\" or \"async\".";
  };
  input.addEventListener("input", filter);
  if (input.value) filter();
}
