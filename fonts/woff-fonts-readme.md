# WOFF fonts explained

WOFF, the Web Open Font Format, is a container that packages an OpenType or TrueType font for delivery on the web. The font inside keeps the same glyph outlines, metrics, kerning and layout tables as the desktop original. WOFF adds compression and a small header so a browser can download the same typeface in fewer bytes. WOFF and WOFF2 are web formats, not install formats; the installable originals are TTF and OTF.

## The two versions

WOFF 1.0 became a W3C Recommendation on 11 December 2012. It compresses each table in the font separately with zlib and allows optional XML metadata and private data blocks next to the font tables.

WOFF 2.0 became a W3C Recommendation on 8 March 2018. It compresses the font as one Brotli stream, applies dedicated transforms to the glyph outline and location tables, and drops the metadata and private blocks of WOFF 1.0. WOFF2 is the smaller and current format, and every browser in current use reads it. Internet Explorer 11 reads WOFF 1.0 only; that is the one reason to ship a WOFF 1.0 companion file.

The registered media types are `font/woff` for WOFF 1.0 and `font/woff2` for WOFF 2.0. Servers that predate those registrations sometimes use `application/font-woff` for WOFF 1.0. Serve `.woff2` as `font/woff2` and `.woff` as `font/woff`, because strict servers and proxies may refuse a mismatched type.

## How much smaller WOFF2 is

Sizes from the Geist v1.10.0 release show the saving on real files. The font data is identical; only the packaging changes.

| File | TTF bytes | WOFF2 bytes | Reduction |
| --- | ---: | ---: | ---: |
| Geist variable, upright | 169,056 | 69,764 | 59% |
| Geist variable, italic | 174,584 | 73,172 | 58% |
| Geist Mono variable, upright | 171,200 | 71,196 | 58% |
| Geist Mono variable, italic | 181,908 | 78,936 | 57% |
| Geist static, one weight | 124,388 to 131,752 | 44,764 to 48,200 | about 61 to 66% |
| Geist Mono static, one weight | 146,800 to 159,428 | 49,568 to 55,900 | about 62 to 69% |

WOFF 1.0 sits between the two formats: smaller than TTF, larger than WOFF2. The Geist release ships no WOFF 1.0 files because current browsers read WOFF2.

## Loading a WOFF2 file with @font-face

An `@font-face` rule names a family, points at one font file, and describes what that file holds. The browser downloads the file only when a rule on the page uses the family.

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
```

- `font-family` is the label page rules use. It can be any name; the conventional choice is the typeface name.
- `src` points at the file with a relative URL. URLs in a stylesheet resolve relative to that stylesheet; URLs inline in a page resolve relative to the page. `format("woff2")` names the container type.
- `font-weight: 100 900` exposes the whole weight axis of a variable file, so any value in that range works. A static file gets its single weight number instead.
- `font-style` is `normal` or `italic` and must match the file. The italic face needs its own rule.
- `font-display: swap` shows fallback text immediately and swaps in the web font when it arrives. The other values are `auto`, `block`, `fallback` and `optional`.
- `unicode-range` limits a rule to a set of code points. It is optional and mainly used when a family is split into subset files.

A static file takes one rule per weight and style:

```css
@font-face {
  font-family: "Geist";
  src: url("geist/Geist-SemiBold.woff2") format("woff2");
  font-weight: 600;
  font-style: normal;
  font-display: swap;
}
```

A fallback stack keeps text readable while a font loads: put the web family first, then a generic family, as in `"Geist", ui-sans-serif, system-ui, sans-serif` for text and `"Geist Mono", ui-monospace, monospace` for code.

## Variable files and static files

A variable font holds several weights in one file. Geist and Geist Mono each ship two variable WOFF2 files, one upright and one italic, with a weight axis from 100 to 900 (Thin to Black). A static file holds one weight and one style; each family ships 18 static WOFF2 files (nine weights, upright and italic).

The two kinds differ beyond count. Static files carry TrueType hinting: `fpgm`, `prep` and `cvt` tables plus per-glyph bytecode, which fits outlines to pixel grids. In the Geist v1.10.0 files, static Geist SemiBold carries 33,858 bytes of glyph instructions and static Geist Mono SemiBold 45,521; the variable files carry none. Static outlines are also simplified for their single weight: the static Geist SemiBold draws lowercase `g` with 43 points where the variable file at weight 600 uses 46. Advance widths agree between the static SemiBold and the variable file at 600 in 974 of 975 Geist glyphs and 1157 of 1159 Geist Mono glyphs.

Hinting sharpens small text on low-density displays and older rasterizers that execute TrueType bytecode; browsers on high-density screens mostly ignore it. Use a variable file when a page needs several weights or arbitrary values from one request, and a static file when one weight is wanted at the smallest size or with hinting active. Do not declare static faces and variable faces under the same `font-family` name, because the browser will pick among conflicting matches unpredictably. A standalone font sheet that embeds every face as a base64 data URI is large because the 18 static faces add most of the bytes next to the variable faces.

## What WOFF does not change

- Coverage: a WOFF2 file carries exactly the character set of the font inside it. Geist covers Latin, Latin Extended, Cyrillic, Vietnamese and a small Greek set; Geist Mono adds box drawing, block elements and operator ligatures. Splitting a family into subsets for smaller downloads is done with separate files and `unicode-range`, as Google Fonts does; the official Geist files are full-coverage single files.
- Metrics: both Geist families use 1000 units per em, ascender 1005, descender -295 and line gap 0, so `line-height: 1.3` matches the natural line box. Geist Mono advances 0.6 em per character, which keeps columns aligned at any size.
- Plainness: WOFF and WOFF2 are only containers. They add no color, no extra weights and no new glyphs.
- Licensing: a container format has no license of its own; the font inside keeps its own terms. Geist and Geist Mono are under the SIL Open Font License 1.1. The license allows use, embedding, modification, redistribution and commercial bundling when the copyright notice and license text travel with the font files. Modified font files must stay under OFL 1.1 and must not use a Reserved Font Name; Geist declares none. The license text sits beside the font files.

## Serving notes and pitfalls

- Cross-origin font requests need an `Access-Control-Allow-Origin` response header. Same-origin files need nothing.
- `<link rel="preload" href="geist/Geist[wght].woff2" as="font" type="font/woff2" crossorigin>` starts a download early; the `crossorigin` attribute is required for font preloads even on the same origin.
- Inlining a font as `data:font/woff2;base64,...` removes a request but adds about a third in size: four variable Geist files of 293,068 bytes become 390,760 characters. Separate files stay cacheable across pages and are smaller.
- Without a real italic face, browsers slant the upright face synthetically. Load the italic file or set `font-synthesis: none` once every needed style is present.
- Loading only the weights a page uses is fine for static files, but each file is a separate request; one variable file often wins for pages with several weights.
- Keep font files in their own folder next to their license text; a moved or renamed file breaks every `url()` that points at it.
- Check the rendered page in a browser before shipping: confirm the font actually loads, italic samples are slanted by a real italic file, fixed weight rows stay on one line, and text does not fall back to a system font.
