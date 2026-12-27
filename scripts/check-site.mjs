import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";

const site = new URL("../docs/", import.meta.url);
const origin = "https://gvastethecreator.github.io/panopticon/";

for (const path of [""]) {
  const titles = new Set();
  const descriptions = new Set();
  const urls = { en: origin + path, es: origin + "es/" + path };
  for (const [language, url] of Object.entries(urls)) {
    const file = new URL(url.slice(origin.length) + "index.html", site);
    const html = readFileSync(file, "utf8");
    const requireText = text => assert(html.includes(text), file.pathname + " needs " + text);
    requireText('<html lang="' + language + '"');
    requireText('rel="canonical" href="' + url + '"');
    requireText('property="og:url" content="' + url + '"');
    requireText('hreflang="' + language + '" aria-current="page"');
    for (const [code, href] of Object.entries({ ...urls, "x-default": urls.en })) {
      requireText('rel="alternate" hreflang="' + code + '" href="' + href + '"');
    }
    titles.add(html.match(/<title>([^<]+)<\/title>/)[1]);
    descriptions.add(html.match(/name="description" content="([^"]+)"/)[1]);
    const image = html.match(/property="og:image" content="([^"]+)"/)[1];
    assert(image.startsWith(origin), image);
    assert(readFileSync(new URL(image.slice(origin.length), site)).length, image);
  }
  assert.equal(titles.size, 2, "Translate both titles");
  assert.equal(descriptions.size, 2, "Translate both descriptions");
}
