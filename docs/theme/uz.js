// Uzbek labels for mdBook's buttons and messages, and a search that accepts any kind of apostrophe.
(() => {
  "use strict";

  // "Show hidden lines" is left out on purpose: mdBook reads that title back to know the button's state.
  const UZ = {
    "Toggle Table of Contents": "Mundarijani ochish yoki yopish",
    "Table of contents": "Mundarija",
    "Change theme": "Rangni almashtirish",
    "Themes": "Ranglar",
    "Auto": "Avtomatik",
    "Light": "Yorug'",
    "Search (`/`)": "Qidirish (/)",
    "Toggle Searchbar": "Qidiruvni ochish yoki yopish",
    "Search this book ...": "Kitobdan qidirish ...",
    "Print this book": "Kitobni chop etish",
    "Git repository": "GitHub'dagi sahifasi",
    "Suggest an edit": "Matnni tuzatish",
    "Page navigation": "Sahifadan sahifaga o'tish",
    "Previous chapter": "Oldingi bo'lim",
    "Next chapter": "Keyingi bo'lim",
    "Run this code": "Kodni ishga tushirish",
    "Copy to clipboard": "Nusxa olish",
    "Copied!": "Nusxa olindi!",
    "Running...": "Ishga tushirilyapti...",
    "No output": "Dastur ekranga hech narsa chiqarmadi",
  };

  const translate = text => UZ[text]
    ?? text
      .replace(/^No search results for '(.*)'\.$/, "“$1” bo'yicha hech narsa topilmadi.")
      .replace(/^(\d+) search results? for '(.*)':$/, "“$2” bo'yicha $1 ta natija:");

  const translateText = element => {
    const uz = translate(element.textContent);
    if (uz !== element.textContent) element.textContent = uz;
  };

  for (const name of ["title", "aria-label", "placeholder"]) {
    for (const element of document.querySelectorAll(`[${name}]`)) {
      element.setAttribute(name, translate(element.getAttribute(name)));
    }
  }
  document.querySelectorAll("button.theme").forEach(translateText);

  document.getElementById("mdbook-help-popup").innerHTML = `
    <h2 class="mdbook-help-title">Klaviatura tugmalari</h2>
    <div>
      <p><kbd>←</kbd> va <kbd>→</kbd> oldingi va keyingi bo'lim</p>
      <p><kbd>S</kbd> yoki <kbd>/</kbd> kitobdan qidirish</p>
      <p><kbd>?</kbd> shu yordam</p>
      <p><kbd>Esc</kbd> yordamni yopish</p>
    </div>`;

  // Texts that mdBook writes later: search summary, program output, "Copied!".
  new MutationObserver(changes => {
    for (const { target } of changes) {
      if (target.matches("#mdbook-searchresults-header, .result, .tooltiptext")) translateText(target);
    }
  }).observe(document.body, { childList: true, subtree: true });

  // The book is written with ', but phones often type o' and g' with ‘, ’ or ʻ.
  // mdBook reads the search box through this property; what the reader sees doesn't change.
  const input = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value");
  Object.defineProperty(document.getElementById("mdbook-searchbar"), "value", {
    get() { return input.get.call(this).replace(/[‘’ʻʼ`´]/g, "'"); },
    set(text) { input.set.call(this, text); },
  });

  // To mark the found words, mdBook compares them with text in which ' has become &#39;.
  const { stemmer } = elasticlunr;
  elasticlunr.stemmer = word => stemmer(word.replaceAll("&#39;", "'"));
})();
