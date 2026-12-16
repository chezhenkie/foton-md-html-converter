# Geist and Geist Mono - research notes

Research date: 2026-12-16. Facts were read from the official repository, release archive, npm registry and Google Fonts endpoints listed under Sources, and file facts were measured from the downloaded archives. Text is ASCII only, so designer names are transliterated.

## Origin

Geist is Vercel's open-source typeface family. Geist Sans and Geist Mono were created by Vercel in collaboration with Basement Studio (https://basement.studio/). Official home: https://vercel.com/font. Official repository: https://github.com/vercel/geist-font.

The Vercel font page says Vercel began with a monospace version and then expanded Geist into Sans, Serif and Pixel. The readme describes Geist Mono as a monospaced companion to Geist Sans for code editors, diagrams, terminals and text-based interfaces, and Geist Sans as a geometric sans-serif based on Swiss typography, meant for headlines, logos, posters and other large display sizes.

Timeline from GitHub and Google Fonts: repository created 2023-10-16; first release 0.9.0 on 2023-10-17; 1.0.0 on 2023-10-27; latest release v1.10.0 on 2026-12-10. Google Fonts METADATA lists date_added 2024-10-02 for Geist and 2024-10-03 for Geist Mono. Google Fonts credits the designers of both families as Andres Briganti, Mateo Zaragoza, Guillermo Rauch, Evil Rabbit, Jose Rago and Facundo Santana.

## License

Both families are under the SIL Open Font License 1.1 (SPDX: OFL-1.1). The GitHub repository license is OFL-1.1, the npm package geist@1.10.0 declares "license": "OFL-1.1", and the shipped font files embed the OFL 1.1 notice in their name tables. The repository has no separate license for code (no MIT or Apache file exists in its tree); its two root texts are both OFL 1.1: LICENSE.txt ("Copyright (c) 2023 Vercel, in collaboration with basement.studio"), also shipped in the npm tarball as LICENSE.txt, and OFL.txt ("Copyright 2026 The Geist Project Authors (https://github.com/vercel/geist-font)"), shipped in the release zip and copied verbatim to fonts/geist/OFL.txt and fonts/geist-mono/OFL.txt.

The release zip's OFL.txt is the only license file in the zip and covers every family in that release (Geist, Geist Mono, Geist Pixel, Geist Serif); a copy sits in each family folder, fonts/geist/OFL.txt and fonts/geist-mono/OFL.txt, beside the font files it covers. The font binaries themselves carry "Copyright 2024 The Geist Project Authors" with the geist-font repository URL (Geist Mono uses the ".git" URL suffix). The npm tarball's LICENSE.txt uses the older 2023 Vercel/Basement Studio copyright line with the same OFL 1.1 body; it was not copied because every file here comes from the release zip.

OFL 1.1 allows use, study, copying, merging, embedding, modification and redistribution, including bundling and selling with software, provided the copyright notice and license accompany the font files, modified versions stay under OFL 1.1, and no Reserved Font Name is used by modified versions. The copyright lines declare no Reserved Font Name, so clause 3 has no named RFN to apply. OFL grants no trademark rights; Geist and Vercel are Vercel names.

## Weights and styles

Both families ship 9 weights: Thin 100, ExtraLight 200, Light 300, Regular 400, Medium 500, SemiBold 600, Bold 700, ExtraBold 800, Black 900. Values come from OS/2 usWeightClass of the static files and from the fvar named instances of the variable fonts. Each weight has upright and italic styles: 18 static styles per family, 36 static files in total.

Variable fonts exist for both upright and italic in both families: one axis, wght, min 100, default 400, max 900; the 9 named instances are exactly the weights above; italic angle is -12 degrees. No other axes (no italic/opsz/wdth axis) are present in Geist or Geist Mono.

Internal name-table family names are "Geist" (not "Geist Sans") and "Geist Mono"; variable defaults are style Regular and Italic, statics use names such as "Geist Bold" and "Geist Bold Italic". CSS and Google Fonts both use the family names "Geist" and "Geist Mono". Geist Mono is its own family, not a width or style of Geist, with isFixedPitch=1 and a 0.6em advance width (600 of 1000 units; measured 24px for "M" at 40px).

Metrics are identical for both families (read from the variable TTFs and static TTFs): unitsPerEm 1000, hhea and typo ascender 1005, descender -295, lineGap 0 (natural line height 1.3em), x-height 530, cap-height 710, usWinAscent 1088, usWinDescent 262 (Geist) or 394 (Geist Mono), fsType 0 (installable embedding allowed), vendor VRCL. Glyph counts: Geist 975 glyphs and 728 cmap entries; Geist Mono 1159 upright glyphs (1148 italic) and 889 cmap entries.

Character coverage probed from cmap: Basic Latin, Latin-1 Supplement, Latin Extended-A, Latin Extended-B, Latin Extended Additional (Vietnamese), Cyrillic (134 codepoints in U+0400-04FF), small sets of Greek, IPA, spacing modifiers, combining diacritics, punctuation, superscripts and subscripts, currency, letterlike symbols, number forms, arrows, math operators, enclosed alphanumerics, geometric shapes, symbols, dingbats and 2 Latin ligatures in U+FB00-FB06. Geist Mono adds Miscellaneous Technical, Control Pictures, Box Drawing (128 codepoints) and Block Elements (32).

## Formats and archive contents

Official formats are WOFF2 (web), TTF (static and variable) and OTF (static only, release zip only). Neither official channel ships WOFF (version 1). All container signatures were checked across the release zip: WOFF2 files start with "wOF2", TTFs with 00 01 00 00, OTFs with "OTTO".

GitHub release v1.10.0 asset geist-font-v1.10.0.zip: 8,835,927 bytes, 146 files, SHA-256 d1d0044f445342e257e83689207d38c0ebb027906b37f353d31ffb773af13232, matching the GitHub release API digest. Layout: OFL.txt, DESCRIPTION.en_us.html, ARTICLE.en_us.html and folders Geist/, GeistMono/, GeistPixel/, GeistSerif/. Each of Geist and GeistMono contains otf/ (18 static OTF), ttf/ (18 static TTF), variable/ (2 variable TTF named Geist[wght].ttf, Geist-Italic[wght].ttf, GeistMono[wght].ttf, GeistMono-Italic[wght].ttf) and webfonts/ (20 WOFF2: the same 18 static stems plus the variable names Geist[wght].woff2, Geist-Italic[wght].woff2, GeistMono[wght].woff2, GeistMono-Italic[wght].woff2).

Sizes in the zip: Geist static WOFF2 44,764-48,200 bytes, variable WOFF2 upright 69,764 and italic 73,172; Geist Mono static WOFF2 49,568-55,900 bytes, variable WOFF2 upright 71,196 and italic 78,936; Geist static TTF 124,388-131,752, variable TTF upright 169,056 and italic 174,584; Geist Mono static TTF 146,800-159,428, variable TTF upright 171,200 and italic 181,908; Geist static OTF 157,508-168,772; Geist Mono static OTF 171,952-181,932.

npm package geist@1.10.0 (tarball https://registry.npmjs.org/geist/-/geist-1.10.0.tgz): 5,275,543 bytes, 152 files, unpacked size 8,297,619 bytes, SHA-256 99d857a86c158a2b509beabc19cf3a2fc06526baf915a39d760a2a7f8c450d56, integrity sha512-se//HRh8eqvCv5jtWppNgmtAegg9tDHEfLJJcd7uJTDD0PLNwD3HcLQISGXzksmKGEEqSOK2mAxU3foHLI1fjQ== (recomputed from the tarball and matched).

npm layout: dist/fonts/geist-sans/ and dist/fonts/geist-mono/ each hold 20 WOFF2 and 20 TTF that are byte-identical (SHA-256 compared for all 80 files) to the zip copies, but some npm names differ: static UltraLight equals zip ExtraLight, UltraBlack equals zip ExtraBold; Geist-Variable.woff2/.ttf equals zip Geist[wght].woff2/.ttf; GeistMono-Variable.woff2/.ttf equals zip GeistMono[wght].woff2/.ttf. The npm package also has dist/css/sans.css and mono.css, Next.js loaders, and WOFF2-only files for Geist Pixel and Geist Serif.

Choice for this folder: all 40 WOFF2 files (20 per family: 2 variable + 18 static) are copied unmodified from the zip webfonts/ folders with their official zip names; no files are renamed; TTF and OTF are not included here. WOFF2 alone is fine for modern browsers (current Chromium/Chrome/Edge, Firefox, Safari), and the official package CSS itself uses only WOFF2; add TTF/OTF from the zip only for legacy support. WOFF v1 exists only in third-party Fontsource packages (5.3.1: @fontsource/geist-sans, @fontsource/geist-mono, @fontsource-variable/geist, @fontsource-variable/geist-mono, @fontsource/geist), which ship split per-weight/per-script WOFF and WOFF2 files and were not used.

## Official distribution channels

GitHub: repository https://github.com/vercel/geist-font, releases at https://github.com/vercel/geist-font/releases. Latest release is v1.10.0 published 2026-12-10 with the single asset geist-font-v1.10.0.zip. Earlier tags: 0.9.0, 0.9.1, 1.0.0, 1.0.1, 1.1.0, 1.3.0, 1.4.0, 1.4.01, 1.4.2, 1.5.0, 1.5.0-alpha, 1.5.1, 1.6.0, 1.7.0, geist@1.7.0, 1.8.0, v1.7.1, v1.7.2, v1.8.1, v1.8.2, v1.9.0, v1.9.1, v1.9.2, v1.10.0 (tag naming is inconsistent).

npm: geist@1.10.0 is the official package (Vercel, repository directory packages/next, license OFL-1.1), https://www.npmjs.com/package/geist. Unrelated names: geist-font@0.0.1 on npm is a security placeholder ("reserved by Bloom Security as part of Project Dibs"), not Vercel's font; the Fontsource packages above are third-party repackaging.

Google Fonts: Geist at https://fonts.google.com/specimen/Geist (METADATA date_added 2024-10-02, CSS API serves v5) and Geist Mono at https://fonts.google.com/specimen/Geist+Mono (date_added 2024-10-03, CSS API serves v6). Geist Pixel is also on Google Fonts; Geist Serif is not, per the readme at v1.10.0. Both families have normal and italic styles, weight range 100..900, license OFL. METADATA subsets: Geist = cyrillic, cyrillic-ext, latin, latin-ext, vietnamese, menu; Geist Mono = the same plus symbols2.

Google Fonts CSS2 API (https://fonts.googleapis.com/css2?family=Geist:wght@100..900&display=swap and the Geist+Mono equivalent, fetched 2026-12-16) returns font-family 'Geist' or 'Geist Mono', font-style normal/italic, font-weight 100 900, font-display swap, and split per-subset WOFF2 files using these unicode-range values (identical for both families, except symbols2 is Geist Mono only):

- latin: U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD
- latin-ext: U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C4, U+2113, U+2C60-2C7F, U+A720-A7FF
- cyrillic: U+0301, U+0400-045F, U+0490-0491, U+04B0-04B1, U+2116
- cyrillic-ext: U+0460-052F, U+1C80-1C8A, U+20B4, U+2DE0-2DFF, U+A640-A69F, U+FE2E-FE2F
- vietnamese: U+0102-0103, U+0110-0111, U+0128-0129, U+0168-0169, U+01A0-01A1, U+01AF-01B0, U+0300-0301, U+0303-0304, U+0308-0309, U+0323, U+0329, U+1EA0-1EF9, U+20AB
- symbols2 (Geist Mono only): U+2000-2001, U+2004-2008, U+200A, U+23B8-23BD, U+2500-259F

Those unicode-range rules are only needed if you copy Google Fonts' split files. The official WOFF2 files in fonts/geist/ and fonts/geist-mono/ are single full-coverage files per style, so no unicode-range is needed here.

## CSS @font-face recipe

The recipe assumes a stylesheet saved inside fonts/ (for example fonts/geist.css). CSS url() paths resolve relative to the stylesheet that contains them, so if the rules are inline in a <style> block of a page sitting next to fonts/, prefix every url with "fonts/". The four rules use the official variable WOFF2 files; font-family, font-weight 100 900, font-style and font-display: swap match the official geist/css/sans.css and mono.css (the official CSS declares only the upright variable face; the italic rules follow the files' actual style and weight range).

```css
@font-face {
  font-family: "Geist";
  src: url("geist/Geist[wght].woff2") format("woff2");
  font-weight: 100 900;
  font-style: normal;
  font-display: swap;
}

@font-face {
  font-family: "Geist";
  src: url("geist/Geist-Italic[wght].woff2") format("woff2");
  font-weight: 100 900;
  font-style: italic;
  font-display: swap;
}

@font-face {
  font-family: "Geist Mono";
  src: url("geist-mono/GeistMono[wght].woff2") format("woff2");
  font-weight: 100 900;
  font-style: normal;
  font-display: swap;
}

@font-face {
  font-family: "Geist Mono";
  src: url("geist-mono/GeistMono-Italic[wght].woff2") format("woff2");
  font-weight: 100 900;
  font-style: italic;
  font-display: swap;
}
```

Recommended stacks (from the official dist/css/sans.css and mono.css):

```css
:root {
  --font-geist-sans: "Geist", ui-sans-serif, system-ui, sans-serif;
  --font-geist-mono: "Geist Mono", ui-monospace, SFMono-Regular, "Roboto Mono", Menlo, Monaco, "Liberation Mono", "DejaVu Sans Mono", "Courier New", monospace;
}
body { font-family: var(--font-geist-sans); }
code, pre { font-family: var(--font-geist-mono); }
```

With the variable rules, any font-weight value from 100 to 900 works, including 400 (normal) and 700 (bold) without extra declarations.

Static files instead of variable: declare one @font-face per file, with font-weight equal to that file's weight number and font-style normal or italic. Stems are Thin 100, ExtraLight 200, Light 300, Regular 400, Medium 500, SemiBold 600, Bold 700, ExtraBold 800, Black 900, prefixed "Geist-" in fonts/geist/ and "GeistMono-" in fonts/geist-mono/. Upright files are <stem>.woff2; italic files append "Italic" to the stem (Geist-BoldItalic.woff2, GeistMono-SemiBoldItalic.woff2). The 400 italic upright-stem exception: upright is <Prefix>-Regular.woff2 and italic is <Prefix>-Italic.woff2, not RegularItalic. Do not mix static and variable rules under the same font-family name; choose one set.

Static example rule:

```css
@font-face {
  font-family: "Geist";
  src: url("geist/Geist-Regular.woff2") format("woff2");
  font-weight: 400;
  font-style: normal;
  font-display: swap;
}
```

## Integration notes for a self-contained HTML page opened from file://

Keep every reference relative. Put the HTML page next to fonts/ (or in a folder above it) and point at the WOFF2 files with relative URLs; never use absolute paths, drive letters or leading slashes. With a stylesheet at fonts/geist.css the recipe above works unchanged; with inline rules in page.html next to fonts/, use url("fonts/geist/Geist[wght].woff2"), url("fonts/geist/Geist-Italic[wght].woff2"), url("fonts/geist-mono/GeistMono[wght].woff2") and url("fonts/geist-mono/GeistMono-Italic[wght].woff2").

file:// verification: a test page loaded from a file:// URL with relative @font-face rules url("../geist/Geist[wght].woff2") and url("../geist-mono/GeistMono[wght].woff2") in headless Chromium reported both FontFace objects with status "loaded". At 40px, Geist text "Simple diagram 0123" measured 384.84px at weight 400, 410.03px at 700 and 426.84px at 900 (the wght axis is live), and Geist Mono "M" measured 24px (0.6em) versus 22px for the generic monospace fallback. Other browsers were not tested in this run.

Bracketed names: the literal "[wght]" in quoted url("...") worked in the tested browser. If a CSS minifier or build tool objects, percent-encode the brackets as %5Bwght%5D inside the URL; do not rename the font files.

unicode-range is not needed with these files because each official WOFF2 holds the full character set; only Google Fonts' split subset files require the unicode-range rules listed above. font-display: swap is the official choice and avoids invisible text while a face loads; no JavaScript, FontFace API or preload is needed for file:// pages. When served over HTTP, serve .woff2 with the font/woff2 MIME type; for <link rel="preload"> add crossorigin.

Single-file fallback: if the page must be one portable HTML file with no sibling folder, inline the WOFF2 bytes as base64 data URIs, for example src: url(data:font/woff2;base64,<base64>) format("woff2"). Base64 adds about 33%: the 4 variable files grow from 293,068 bytes to 390,760 characters (about 391 KB); the 2 upright variable files grow from 140,960 bytes to 187,948 characters (about 188 KB). Shipping the fonts/ folder next to the page is smaller and keeps files cacheable.

Line box and fallbacks: both families have unitsPerEm 1000, ascender 1005, descender -295 and lineGap 0, so line-height: 1.3 matches the natural line box; x-height is 0.53em and cap-height 0.71em. Geist Mono advances 0.6em per character, so a 0.6em monospace fallback keeps diagram columns from shifting; the official stacks (ui-sans-serif/system-ui; ui-monospace/SFMono-Regular/Roboto Mono/Menlo/Monaco/Liberation Mono/DejaVu Sans Mono/Courier New) are the simple fallback choice. Set font-synthesis: none (or load the matching real style) if synthetic bold/italic is unwanted when only some styles are loaded.

Family selection: "Geist Mono" must be named explicitly for code, pre and diagram text; "Geist" does not select it. Only load italic faces if italic is used; otherwise browsers synthesize oblique for <em> and font-style: italic. Size budget with variable WOFF2: upright plus italic for both families is 293,068 bytes; upright only is 140,960 bytes.

## File manifest

The manifest covers 42 files under fonts/: 40 WOFF2 font files plus 2 copies of the license text, one in each family folder. Sizes are bytes and hashes are SHA-256 of the exact file bytes. Nothing is renamed: fonts/geist/ mirrors the release zip's Geist/webfonts/ and fonts/geist-mono/ mirrors GeistMono/webfonts/. This research notes file is not listed in its own manifest. fonts/geist/fontsheet-geist.html and fonts/geist-mono/fontsheet-geist-mono.html hold a fontsheet page for each family, fonts/fontsheet-template.html in fonts root is the reusable single-family fontsheet template, and fonts/template-info.md is the generic agent guide for the template; none of those files is listed in the manifest.

| Path relative to fonts/ | Bytes | SHA-256 |
| --- | ---: | --- |
| geist/Geist-Black.woff2 | 46572 | 50d8f36cb278c13824dae577355091d8acfe22f970be6fd9401c09d1e71702ce |
| geist/Geist-BlackItalic.woff2 | 47892 | 400a248156836d774e0f8ec4df0b8542951e220cc8510a565422a7b36ea84a6d |
| geist/Geist-Bold.woff2 | 46668 | 057975b0aee7fd4a336bd7369d628d4a01d09fb2fc29e6c272f3fa06734229b6 |
| geist/Geist-BoldItalic.woff2 | 47980 | 617852a9e41b3238f6d99b22ab692029cef49078d0a355fc5176e17d80b1551d |
| geist/Geist-ExtraBold.woff2 | 46644 | c4a5445aef15e3feeb2013402977056a9c6e746a4f255ebd9f49c638f278f453 |
| geist/Geist-ExtraBoldItalic.woff2 | 48200 | 7ad5aa57b5fb7fee0f9fc224995a8037dcc48126c1a9f04599fa8511532bac9f |
| geist/Geist-ExtraLight.woff2 | 45472 | d2728bfc97779d01f1d9550ecbc3ead4f1790dbaa31d0e302a194323cf2c3c55 |
| geist/Geist-ExtraLightItalic.woff2 | 47112 | 56a63b23c84627a08bab46a7a2e700aad9354801df27ca293219524fb47eaf62 |
| geist/Geist-Italic.woff2 | 46908 | 9c6aec31b59f9e84b1882a2c7738104d062ccacc96f81f77e0104e8be97701c9 |
| geist/Geist-Italic[wght].woff2 | 73172 | 8f9705d0a8cec531072ca8e62fe5409f1ed8142ab7427f312b47035acf0a9e68 |
| geist/Geist-Light.woff2 | 45492 | f2c61e8fceda23bf4cd5ede765f280f5a5c955f8f15afe38046feb0d3d9f9604 |
| geist/Geist-LightItalic.woff2 | 47192 | 9d8efe148238f98537d2340c1854c2096c9369ce453fc8d549fcf5f6c4fa2a7b |
| geist/Geist-Medium.woff2 | 46372 | da21ed62b9e20289afbd1431aed040f7235a77bb06e1b17a52664dc696280439 |
| geist/Geist-MediumItalic.woff2 | 47944 | a0469bdceb8d6bee6db5ae81609c836b7e31913e79872d46f4eebc7d782f7b92 |
| geist/Geist-Regular.woff2 | 45164 | 67134cb0365180315035d6495c16472aba5131a1199d45f3a269145212bf046e |
| geist/Geist-SemiBold.woff2 | 46444 | 8f6d7e7ed5edd4ef2d58ca0cfa78f028da3a1ae2f401e5a6654bcb5cd3e50adb |
| geist/Geist-SemiBoldItalic.woff2 | 48092 | cb04c56015f1178e988f314e616a6e50b1291d90564b63ad8449fc24e925b439 |
| geist/Geist-Thin.woff2 | 44764 | 2ee54824ac216c4b3aebf0e5f2b4432e6386bed172499028ec59e4f40c0d8a51 |
| geist/Geist-ThinItalic.woff2 | 46348 | 098d15593061ae1fe86ec7dab3b2f37875f57b75644174c5f0f7bb528de64b40 |
| geist/Geist[wght].woff2 | 69764 | 67bf41ef6cef0fc7d3e1e5abe1e04e1e1d4ba0792ae2da13658b72c1b6b7c2ef |
| geist-mono/GeistMono-Black.woff2 | 52120 | 09dde51f6bbfdae45dcd3ba1c5ae00d2f60a38dfcb0883954291e5d880028d2c |
| geist-mono/GeistMono-BlackItalic.woff2 | 55820 | ff32f13a7488f4c153b83b22d720b44199086b550132c3922565b2eb47fb8622 |
| geist-mono/GeistMono-Bold.woff2 | 51772 | cd72743e8a99f2eab9c07754e969475cc21cd58c395d2a8e1544667293d03bcf |
| geist-mono/GeistMono-BoldItalic.woff2 | 55560 | 16aebfedccd821bad14313df318775154c72cc3cc42b30301fa2df6763d7be95 |
| geist-mono/GeistMono-ExtraBold.woff2 | 51980 | 89ac4becac1afbdb9804c3ef8baa0431b752c62151792e38de5d2e671dec72ca |
| geist-mono/GeistMono-ExtraBoldItalic.woff2 | 55900 | 623a5c69b6559730318a195c7e7a88d1016f34c98fbaa953561bf3f9a531700a |
| geist-mono/GeistMono-ExtraLight.woff2 | 50228 | 2108c1f38e3f192e99d13826bd0f49b4d4898c4be1a4e982c7e0452713e2e086 |
| geist-mono/GeistMono-ExtraLightItalic.woff2 | 53652 | 7cf2d5a52ea27ef86e82f3f6630e3ff92458ee4bd288ea024f489841c3cc64a4 |
| geist-mono/GeistMono-Italic.woff2 | 53920 | f7e0788d25b2f3a62972d53aeb1dd1e526d0f85d78d4dac7cd504073c0e4480e |
| geist-mono/GeistMono-Italic[wght].woff2 | 78936 | 91c98ea1f2d6a313e939546b3ff1cb56ca1afd35f4f158e1c9283af3f3a88457 |
| geist-mono/GeistMono-Light.woff2 | 50724 | c3d7696a0d48ab7a4055349e5637db232e87c106f32f7eff76aa8eb12084552e |
| geist-mono/GeistMono-LightItalic.woff2 | 53984 | 80d6a3d8f70af0f00085da62fe20673700877197f0c8c614e93716ec1fa2a69b |
| geist-mono/GeistMono-Medium.woff2 | 51484 | 4698ccdcc393ba1c6304e7a9ff8d9ffaf892dfafdcec59ec6e765fde1a5524d0 |
| geist-mono/GeistMono-MediumItalic.woff2 | 55180 | a750ad613a4f19da5c8475f52f84abb899071262c3a2a21a78b00aa396012a8b |
| geist-mono/GeistMono-Regular.woff2 | 50460 | 411d3d78ef97cd251ee6ea3a1d3d73466a903b75a8eb92a927cfeca1b29e76e2 |
| geist-mono/GeistMono-SemiBold.woff2 | 51400 | 9aa8ff85c2d776f81e405449e47f5eb5cf3197a50230a96cfae09915bb97d884 |
| geist-mono/GeistMono-SemiBoldItalic.woff2 | 55356 | 93e88568b4edac861c73a8e410cba5e58a6e87cddcbd8e0a1f19730756ad349c |
| geist-mono/GeistMono-Thin.woff2 | 49568 | e1f044a5ef4254585042ae125f2d76cb6cd20d3d99bdde709992b361792d0534 |
| geist-mono/GeistMono-ThinItalic.woff2 | 52660 | fee01d03cf98028336eb3c6c3f90bc0e2829d28c3ba509e8679237658c3db43a |
| geist-mono/GeistMono[wght].woff2 | 71196 | a3046bc79f8898944237f1a313717eb814d269de934e00f8ab9501d473f84c6e |
| geist/OFL.txt | 4384 | 021caa749f89fecd7c2e40a50499de29e84d2bc19251659b47d499c2fbfffc17 |
| geist-mono/OFL.txt | 4384 | 021caa749f89fecd7c2e40a50499de29e84d2bc19251659b47d499c2fbfffc17 |

Totals: fonts/geist/ 21 files and 988,580 bytes; fonts/geist-mono/ 21 files and 1,106,284 bytes; WOFF2 total 2,086,096 bytes; OFL.txt copies 2 x 4,384 bytes.

## Sources

- Repository and readme: https://github.com/vercel/geist-font , https://raw.githubusercontent.com/vercel/geist-font/main/readme.md , https://raw.githubusercontent.com/vercel/geist-font/main/packages/next/README.md
- License texts: https://raw.githubusercontent.com/vercel/geist-font/main/LICENSE.txt , https://raw.githubusercontent.com/vercel/geist-font/main/OFL.txt
- Release: https://github.com/vercel/geist-font/releases/tag/v1.10.0 , https://github.com/vercel/geist-font/releases/download/v1.10.0/geist-font-v1.10.0.zip , GitHub API release list and asset metadata (digest sha256:d1d0044f445342e257e83689207d38c0ebb027906b37f353d31ffb773af13232)
- npm: https://registry.npmjs.org/geist/latest , https://registry.npmjs.org/geist/-/geist-1.10.0.tgz (dist/css/sans.css, dist/css/mono.css, package.json, LICENSE.txt inspected inside), https://www.npmjs.com/package/geist , Fontsource metadata https://registry.npmjs.org/@fontsource/geist-sans/latest and sibling packages
- Vercel font page: https://vercel.com/font
- Google Fonts: https://fonts.google.com/specimen/Geist , https://fonts.google.com/specimen/Geist+Mono , https://raw.githubusercontent.com/google/fonts/main/ofl/geist/METADATA.pb , https://raw.githubusercontent.com/google/fonts/main/ofl/geistmono/METADATA.pb , CSS2 API https://fonts.googleapis.com/css2?family=Geist:wght@100..900&display=swap and https://fonts.googleapis.com/css2?family=Geist+Mono:wght@100..900&display=swap
