# Third-party notices / Сторонние компоненты Arbi

Этот документ содержит сведения о сторонних компонентах arbi-terminal,
применимые авторские уведомления и лицензионные тексты. Лицензии этих материалов
сохраняются отдельно от [Apache License 2.0](LICENSE) собственного кода Arbi.
В зависимости от платформы и конфигурации конкретная сборка использует
соответствующее подмножество перечисленных компонентов.

- [Темы оформления, шрифты и иконки](#third-party-assets)
- [Общие определения protobuf Google](#third-party-google)
- [Библиотеки Rust и Cargo](#third-party-rust)
- [Полные условия MIT](#license-mit)
- [Полные условия Apache-2.0](#license-apache)

Одинаковые полные условия приведены один раз; отдельные copyright и notices
связаны с соответствующими компонентами. При распространении программы этот
документ следует сохранять вместе с применимыми лицензионными материалами.
Дополнительные требования отдельных лицензий, включая доступность исходников
и условия распространения адаптаций, сохраняют силу.

<a id="third-party-assets"></a>
## Темы оформления, шрифты и иконки

Этот раздел относится к перечисленным сторонним ресурсам. Лицензии их исходных авторов сохраняются; лицензия Apache-2.0 собственного кода Arbi не заменяет эти условия. Общие полные условия [MIT](#license-mit) и [Apache-2.0](#license-apache) приведены в этом документе; отдельные copyright notices ниже относятся к указанным компонентам.

### Темы оформления Arbi

В `crates/frontend/assets/themes/` находятся 16 JSON-файлов с 27 именованными вариантами тем. Темы меняют внешний вид интерфейса. Из них 15 файлов, кроме `night-owl.json`, адаптированы из [GPUI Kit v0.9.0](https://github.com/longbridge/gpui-kit/tree/v0.9.0/themes). В сохранённые варианты Arbi добавлено `"shadow": true`; их палитры сохранены. В `hybrid.json` и `molokai.json` оставлены только тёмные варианты. `night-owl.json` отдельно переводит палитры Night Owl и Light Owl в ключи GPUI.

Уведомление GPUI Kit v0.9.0 и v0.10.0 для его собственного вклада:


```text
Copyright 2024 - 2026 Longbridge <https://longbridge.com>

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```


Полные условия: [Apache-2.0](#license-apache). Для исходных палитр также сохраняются следующие лицензии и атрибуции.

| Файл и варианты | Исходный автор / первичный источник | Условия исходной темы |
| --- | --- | --- |
| `alduin.json`: Alduin | [Alessandro Yorba / Alduin](https://github.com/AlessandroYorba/Alduin) | MIT |
| `asciinema.json`: Asciinema | [Marcin Kulik / asciinema-player](https://github.com/asciinema/asciinema-player/blob/develop/src/less/themes/_asciinema.less) | Apache-2.0 |
| `aurora.json`: Aurora Light | [Longbridge / GPUI Kit](https://github.com/longbridge/gpui-kit/blob/v0.9.0/themes/aurora.json) | Apache-2.0 |
| `ayu.json`: Ayu Light; Ayu Dark | [Ike Ku / Ayu через Zed](https://github.com/zed-industries/zed/tree/e62dd2a0e584154886ff86cc1e9e3e060558b977/assets/themes/ayu) | MIT |
| `catppuccin.json`: Catppuccin Latte; Catppuccin Frappe; Catppuccin Macchiato; Catppuccin Mocha | [Catppuccin](https://github.com/catppuccin/catppuccin) | MIT |
| `everforest.json`: Everforest Light; Everforest Dark | [sainnhe / Everforest](https://github.com/sainnhe/everforest) | MIT |
| `flexoki.json`: Flexoki Light; Flexoki Dark | [Steph Ango / Flexoki](https://github.com/kepano/flexoki) | MIT |
| `gruvbox.json`: Gruvbox Light; Gruvbox Dark | [Pavel Pertsev (morhetz) / Gruvbox](https://github.com/morhetz/gruvbox) | MIT, объявленная автором; см. атрибуцию ниже |
| `hybrid.json`: Hybrid Dark | [w0ng / vim-hybrid](https://github.com/w0ng/vim-hybrid) | MIT |
| `jellybeans.json`: Jellybeans | [NanoTech / jellybeans.vim](https://github.com/nanotech/jellybeans.vim) | MIT |
| `molokai.json`: Molokai Dark | [Tomas Restrepo / Molokai](https://github.com/tomasr/molokai); исходная атрибуция Monokai — Wimer Hazenberg | MIT |
| `night-owl.json`: Night Owl; Light Owl | [Sarah Drasner / Night Owl](https://github.com/sdras/night-owl-vscode-theme) | MIT |
| `solarized.json`: Solarized Light; Solarized Dark | [Ethan Schoonover / Solarized](https://github.com/altercation/solarized) | MIT |
| `spaceduck.json`: Spaceduck | [pineapplegiant / Spaceduck](https://github.com/pineapplegiant/spaceduck) | MIT |
| `tokyonight.json`: Tokyo Night; Tokyo Storm; Tokyo Moon | [Folke Lemaitre / TokyoNight](https://github.com/folke/tokyonight.nvim) | Apache-2.0 |
| `twilight.json`: Twilight | [Michael Sheets / TextMate themes bundle](https://github.com/textmate/themes.tmbundle/blob/master/Themes/Twilight.tmTheme); GPUI credits MacroMates | [TextMate permission](#assets-textmate-permission) |

Уведомления авторов MIT-тем ниже относятся к соответствующим строкам таблицы; полный текст разрешения и отказа от гарантий — [MIT](#license-mit).

**Night Owl и Light Owl**
```text
Copyright (c) 2018 Sarah Drasner
```


**Alduin**
```text
Copyright (c) 2020 Alessandro Yorba
```


**Ayu**
```text
Copyright (c) 2016 Ike Ku
```


**Catppuccin**
```text
Copyright (c) 2021 Catppuccin
```


**Everforest**
```text
Copyright (c) 2019 sainnhe
```


**Flexoki**
```text
Copyright (c) 2023 Steph Ango
```


**Hybrid**
```text
Copyright (c) 2011 Ethan Schoonover
Copyright (c) 2009-2012 NanoTech
Copyright (c) 2012 w0ng
```


**Jellybeans**
```text
Copyright (c) 2009-2019 NanoTech
```


**Molokai**
```text
monokai theme copyright Wimer Hazenberg.

molokai.vim source code is licensed as follows:

The MIT License (MIT)

Copyright (c) 2011 Tomas Restrepo
```


**Solarized**
```text
Copyright (c) 2011 Ethan Schoonover
```


**Spaceduck**
```text
Copyright (c) 2020 pineapplegiant
```


**Gruvbox.** Автор: Pavel Pertsev (morhetz), `morhetz@gmail.com`. В [README](https://github.com/morhetz/gruvbox#license) автор объявляет `MIT/X11`; в [package.json](https://github.com/morhetz/gruvbox/blob/master/package.json) указаны `"author": "Pavel Pertsev <morhetz@gmail.com>"` и `"license": "MIT"`. Применяются [условия MIT](#license-mit). Отдельная авторская строка copyright с годом в проверенных первичных материалах не найдена; год здесь не добавляется.

**Asciinema.** Источник палитры сопоставлен с `asciinema-player`; точная версия первоначального импорта палитры в GPUI не установлена. Применяются [условия Apache-2.0](#license-apache). Исходное уведомление:


```text
   Copyright 2011-2021 Marcin Kulik

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```


**TokyoNight.** Источник — Folke Lemaitre / `folke/tokyonight.nvim`, [лицензия Apache-2.0](https://github.com/folke/tokyonight.nvim/blob/main/LICENSE). В проверенном LICENSE нет отдельной заполненной авторской строки copyright; она здесь не выдумывается.

**Коллекция iTerm2-Color-Schemes.** Для её собственного вклада сохраняются следующие уведомления и [MIT](#license-mit):


```text
Copyright (c) 2011 to Present Mark Badolato

This license covers the iTerm-Color-Schemes repository collection of themes. 

The copyright/license for each individual theme belongs to the author of that theme.
```


<a id="assets-textmate-permission"></a>

### Twilight — разрешение TextMate

Исходная тема — [Twilight.tmTheme](https://github.com/textmate/themes.tmbundle/blob/master/Themes/Twilight.tmTheme), автор в файле — **Michael Sheets**. GPUI JSON указывает **MacroMates**. Для исходного TextMate themes bundle действует следующее полное разрешение из [README](https://github.com/textmate/themes.tmbundle#license); для GPUI-адаптации также сохранено уведомление Longbridge выше.
```text
# License

If not otherwise specified (see below), files in this repository fall under the following license:

	Permission to copy, use, modify, sell and distribute this
	software is granted. This software is provided "as is" without
	express or implied warranty, and with no claim as to its
	suitability for any purpose.

An exception is made for files in readable text which contain their own license information, or files where an accompanying file exists (in the same directory) with a “-license” suffix added to the base-name name of the original file, and an extension of txt, html, or similar. For example “tidy” is accompanied by “tidy-license.txt”.
```


### Встроенные Default Light / Dark и цветовая палитра GPUI

`gpui-component 0.10.0` также включает `src/theme/default-theme.json` (Default Light и Default Dark) и `src/theme/default-colors.json`. Они используют палитру **shadcn/ui**, [ui.shadcn.com](https://ui.shadcn.com); исходная ссылка палитры закреплена в зависимости на [shadcn/ui a46eea77a6680fc40cee9fa1f209e77931068f35](https://github.com/shadcn-ui/ui/blob/a46eea77a6680fc40cee9fa1f209e77931068f35/apps/v4/public/r/colors/index.json). Лицензия источника — [MIT](https://github.com/shadcn-ui/ui/blob/a46eea77a6680fc40cee9fa1f209e77931068f35/LICENSE.md), полный текст — [MIT](#license-mit). Для адаптации GPUI сохраняется уведомление Longbridge выше.

```text
Copyright (c) 2023 shadcn
```


### Иконки GPUI Kit, Lucide и Feather

Arbi регистрирует `gpui_kit::assets::AllAssets`. Каталог `gpui-kit-assets 0.10.0` (исходный коммит [f697c3133d55c64fa8a5b67926147fb3dadd276d](https://github.com/longbridge/gpui-kit/tree/f697c3133d55c64fa8a5b67926147fb3dadd276d/crates/assets)) содержит 1 818 SVG из **Lucide 1.43.0** и 12 сохранённых SVG GPUI. Каталог включается шаблоном `assets/icons/**/*.svg`.

Сохранённые SVG GPUI: `close.svg`, `dash.svg`, `github.svg`, `inspector.svg`, `resize-corner.svg`, `sort-ascending.svg`, `sort-descending.svg`, `star-fill.svg`, `window-close.svg`, `window-maximize.svg`, `window-minimize.svg`, `window-restore.svg`. Для вклада GPUI сохраняются уведомление Longbridge и [Apache-2.0](#license-apache); историческое авторство каждого из этих файлов отдельно не устанавливалось.

Оригинальное объединённое уведомление [Lucide 1.43.0 LICENSE](https://github.com/lucide-icons/lucide/blob/1.43.0/LICENSE) включает ISC и перечисленные производные Feather-иконки под MIT. Ниже сохранены ISC полностью, исходный список Feather и copyright Cole Bemis; полный MIT grant и warranty для этого списка — [MIT](#license-mit).


```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis
```


### Шрифты

В `crates/frontend/assets/fonts/` включены следующие файлы. Они поставляются отдельно от лицензии кода Arbi под SIL Open Font License 1.1. Версии ниже взяты из метаданных самих TTF; сопоставлены оригинальные тексты лицензий.

| Файлы | Версия / исходный проект | Полная лицензия |
| --- | --- | --- |
| `Inter-Regular.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf` | `Version 4.001;git-9221beed3`, [The Inter Project](https://github.com/rsms/inter/tree/9221beed3) | OFL 1.1 ниже |
| `JetBrainsMono-Regular.ttf` | `Version 2.304`, [JetBrains Mono v2.304](https://github.com/JetBrains/JetBrainsMono/tree/v2.304) | OFL 1.1 ниже |

**Inter — полный исходный текст:** [LICENSE.txt](https://github.com/rsms/inter/blob/9221beed3/LICENSE.txt).
```text
Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION AND CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```


**JetBrains Mono — полный исходный текст:** [OFL.txt](https://github.com/JetBrains/JetBrainsMono/blob/v2.304/OFL.txt).
```text
Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded, 
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```


<a id="license-mit"></a>

## MIT License — общие условия

Этот текст применяется к компонентам, для которых выше или в других разделах этого документа указана MIT. Соответствующие copyright notices и дополнительная атрибуция приведены рядом с компонентами и сохраняются вместе с этим полным разрешением. Текст не заменяет и не добавляет авторские copyright notices.


```text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```


<a id="third-party-google"></a>
## Google common protobuf types

The following files contain modified, reduced copies of Google common protobuf type definitions from [googleapis/googleapis](https://github.com/googleapis/googleapis):

| File in Arbi | Upstream reference, reviewed revision `1b846c0dcb736c29865031195cf9538133c80ee5` |
| --- | --- |
| `crates/backend/proto/google/type/decimal.proto` | [google/type/decimal.proto](https://github.com/googleapis/googleapis/blob/1b846c0dcb736c29865031195cf9538133c80ee5/google/type/decimal.proto) |
| `crates/backend/proto/google/type/money.proto` | [google/type/money.proto](https://github.com/googleapis/googleapis/blob/1b846c0dcb736c29865031195cf9538133c80ee5/google/type/money.proto) |
| `crates/backend/proto/google/type/interval.proto` | [google/type/interval.proto](https://github.com/googleapis/googleapis/blob/1b846c0dcb736c29865031195cf9538133c80ee5/google/type/interval.proto) |

Changes in Arbi: upstream comments and language-specific file options have been omitted, and formatting has been simplified. The protobuf declarations in these three files have been retained. The original copyright and license notice is reproduced below.

The following original copyright and license notice applies to all three files:

```text
Copyright 2026 Google LLC

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

The complete Apache License, Version 2.0 is included in the accompanying [LICENSE](LICENSE) file.


<a id="third-party-rust"></a>
## Зависимости Rust и Cargo

Ниже перечислены **611 версий сторонних пакетов** из default-графа `app` по normal-зависимостям без proc-macro-only путей для `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu` и `x86_64-pc-windows-msvc`. Это объединение платформенных вариантов; оно не означает, что все пакеты входят в каждый дистрибутив. Набор optional/native features и состав конкретных готовых сборок отдельно не подтверждены. Build-only, dev/test и proc-macro-only зависимости в перечень не включены.

Перечень соответствует Cargo.lock с SHA-256 `2dc56e096f6a5bea664f22ad30c2b646209986148d9cc7a9805ae887ab20e19c`. Исходники Cargo-зависимостей разрешаются отдельно; этот раздел также сохраняет уведомления для сборок, включающих соответствующие компоненты. Лицензия собственного кода не заменяет лицензии перечисленных компонентов.

В таблице показана выбранная разрешительная альтернатива там, где upstream явно предоставляет `OR`; дополнительные условия `AND` и отдельные notices вложенного кода сохранены. Полные общие условия [MIT](#license-mit) и [Apache-2.0](#license-apache) приведены в этом документе. Авторские сведения ниже воспроизводят предоставленные уведомления; author credits из Cargo.toml обозначены отдельно и не объявляются правообладателями.

| Пакет | Версия | Лицензия / выбранная альтернатива | Уведомления |
| --- | --- | --- | --- |
| accesskit | 0.24.1 | [MIT](#license-mit) | [N001](#cargo-notice-001) |
| accesskit_atspi_common | 0.19.1 | [MIT](#license-mit) | [N001](#cargo-notice-001) |
| accesskit_consumer | 0.38.0 | [MIT](#license-mit) | [N001](#cargo-notice-001) |
| accesskit_macos | 0.26.3 | [MIT](#license-mit) | [N001](#cargo-notice-001) |
| accesskit_unix | 0.22.1 | [MIT](#license-mit) | [N001](#cargo-notice-001) |
| accesskit_windows | 0.34.0 | [MIT](#license-mit) | [N001](#cargo-notice-001) |
| addr2line | 0.27.1 | [MIT](#license-mit) | [N002](#cargo-notice-002) |
| adler2 | 2.0.1 | [MIT](#license-mit) | [N003](#cargo-notice-003), [T001](#cargo-license-text-001) |
| aes | 0.8.4 | [MIT](#license-mit) | [N004](#cargo-notice-004) |
| aes | 0.9.3 | [MIT](#license-mit) | [N005](#cargo-notice-005) |
| ahash | 0.8.12 | [MIT](#license-mit) | [N006](#cargo-notice-006) |
| aho-corasick | 1.1.4 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N008](#cargo-notice-008) |
| allocator-api2 | 0.2.21 | [MIT](#license-mit) | [N009](#cargo-notice-009) |
| anyhow | 1.0.105 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| apple-native-keyring-store | 1.0.2 | [MIT](#license-mit) | [N011](#cargo-notice-011) |
| arc-swap | 1.9.3 | [MIT](#license-mit) | [N012](#cargo-notice-012) |
| arrayref | 0.3.9 | BSD-2-Clause | [N013](#cargo-notice-013), [T002](#cargo-license-text-002) |
| arrayvec | 0.7.6 | [MIT](#license-mit) | [N014](#cargo-notice-014) |
| as-raw-xcb-connection | 1.0.1 | [MIT](#license-mit) | [N015](#cargo-notice-015) |
| ash | 0.38.0+1.3.281 | [MIT](#license-mit) | [N016](#cargo-notice-016), [N017](#cargo-notice-017) |
| ashpd | 0.13.13 | [MIT](#license-mit) | [N018](#cargo-notice-018) |
| async-broadcast | 0.7.2 | [MIT](#license-mit) | [N019](#cargo-notice-019), [N020](#cargo-notice-020) |
| async-channel | 2.5.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| async-executor | 1.14.0 | [MIT](#license-mit) | [N022](#cargo-notice-022) |
| async-fs | 2.2.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| async-io | 2.6.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| async-lock | 3.4.2 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| async-net | 2.0.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| async-process | 2.5.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| async-signal | 0.2.14 | [MIT](#license-mit) | [N023](#cargo-notice-023) |
| async-task | 4.7.1 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| atoi | 2.0.0 | [MIT](#license-mit) | [N024](#cargo-notice-024) |
| atomic-waker | 1.1.2 | [MIT](#license-mit) | [N025](#cargo-notice-025) |
| atspi | 0.29.0 | [MIT](#license-mit) | [N026](#cargo-notice-026) |
| atspi-common | 0.13.0 | [MIT](#license-mit) | [N026](#cargo-notice-026) |
| atspi-proxies | 0.13.0 | [MIT](#license-mit) | [N026](#cargo-notice-026) |
| aws-lc-rs | 1.16.3 | [Apache-2.0](#license-apache) AND ISC | [N027](#cargo-notice-027) |
| aws-lc-sys | 0.40.0 | [Apache-2.0](#license-apache) AND BSD-3-Clause AND ISC AND [MIT](#license-mit) | [N028](#cargo-notice-028), [N029](#cargo-notice-029) |
| axum | 0.8.9 | [MIT](#license-mit) | [N030](#cargo-notice-030) |
| axum-core | 0.5.5 | [MIT](#license-mit) | [N031](#cargo-notice-031) |
| backon | 1.6.0 | [Apache-2.0](#license-apache) | [N032](#cargo-notice-032) |
| backtrace | 0.3.77 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| base62 | 2.2.6 | [MIT](#license-mit) | [N034](#cargo-notice-034) |
| base64 | 0.22.1 | [MIT](#license-mit) | [N035](#cargo-notice-035) |
| base64 | 0.23.1 | [MIT](#license-mit) | [N036](#cargo-notice-036) |
| bit-set | 0.10.0 | [MIT](#license-mit) | [N037](#cargo-notice-037) |
| bit-vec | 0.9.1 | [MIT](#license-mit) | [N038](#cargo-notice-038) |
| bit_field | 0.10.3 | [MIT](#license-mit) | [N039](#cargo-notice-039) |
| bitflags | 1.3.2 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| bitflags | 2.13.2 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| block-buffer | 0.10.4 | [MIT](#license-mit) | [N041](#cargo-notice-041) |
| block-buffer | 0.12.1 | [MIT](#license-mit) | [N042](#cargo-notice-042) |
| block-padding | 0.3.3 | [MIT](#license-mit) | [N041](#cargo-notice-041) |
| block-padding | 0.4.2 | [MIT](#license-mit) | [N042](#cargo-notice-042) |
| block2 | 0.6.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| blocking | 1.7.0 | [MIT](#license-mit) | [N044](#cargo-notice-044) |
| bstr | 1.13.1 | [MIT](#license-mit) | [N045](#cargo-notice-045), [N046](#cargo-notice-046) |
| bytemuck | 1.25.2 | [MIT](#license-mit) | [N047](#cargo-notice-047), [N048](#cargo-notice-048) |
| byteorder | 1.5.0 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N008](#cargo-notice-008) |
| byteorder-lite | 0.1.0 | [MIT](#license-mit) | [N008](#cargo-notice-008) |
| bytes | 1.11.0 | [MIT](#license-mit) | [N049](#cargo-notice-049) |
| calloop | 0.14.5 | [MIT](#license-mit) | [N050](#cargo-notice-050) |
| calloop-wayland-source | 0.4.1 | [MIT](#license-mit) | [N051](#cargo-notice-051) |
| cbc | 0.1.2 | [MIT](#license-mit) | [N052](#cargo-notice-052) |
| cbc | 0.2.1 | [MIT](#license-mit) | [N052](#cargo-notice-052) |
| cfg-if | 1.0.4 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| chacha20 | 0.10.0 | [MIT](#license-mit) | [N053](#cargo-notice-053) |
| chrono | 0.4.45 | [MIT](#license-mit) | [N054](#cargo-notice-054) |
| cipher | 0.4.4 | [MIT](#license-mit) | [N055](#cargo-notice-055) |
| cipher | 0.5.2 | [MIT](#license-mit) | [N056](#cargo-notice-056) |
| cmov | 0.5.4 | [MIT](#license-mit) | [N057](#cargo-notice-057) |
| codespan-reporting | 0.13.1 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| color_quant | 1.1.0 | [MIT](#license-mit) | [N059](#cargo-notice-059) |
| concurrent-queue | 2.5.0 | [MIT](#license-mit) | [N060](#cargo-notice-060) |
| const-oid | 0.10.2 | [MIT](#license-mit) | [N061](#cargo-notice-061) |
| const-random | 0.1.18 | [MIT](#license-mit) | [N062](#cargo-notice-062) |
| constant_time_eq | 0.6.1 | [Apache-2.0](#license-apache) | [N063](#cargo-notice-063), [N064](#cargo-notice-064), [N065](#cargo-notice-065) |
| core-foundation | 0.9.4 | [MIT](#license-mit) | [N066](#cargo-notice-066) |
| core-foundation | 0.10.1 | [MIT](#license-mit) | [N066](#cargo-notice-066) |
| core-foundation-sys | 0.8.7 | [MIT](#license-mit) | [N066](#cargo-notice-066) |
| core-graphics | 0.24.0 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N066](#cargo-notice-066) |
| core-graphics-types | 0.2.0 | [MIT](#license-mit) | [N066](#cargo-notice-066) |
| core-text | 21.0.0 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N066](#cargo-notice-066) |
| core_maths | 0.1.1 | [MIT](#license-mit) | [N068](#cargo-notice-068) |
| cosmic-text | 0.19.0 | [MIT](#license-mit) | [N069](#cargo-notice-069) |
| cpubits | 0.1.1 | [MIT](#license-mit) | [N070](#cargo-notice-070) |
| cpufeatures | 0.2.17 | [MIT](#license-mit) | [N071](#cargo-notice-071) |
| cpufeatures | 0.3.0 | [MIT](#license-mit) | [N071](#cargo-notice-071) |
| crc | 3.4.0 | [MIT](#license-mit) | [N072](#cargo-notice-072) |
| crc-catalog | 2.4.0 | [MIT](#license-mit) | [N073](#cargo-notice-073), [N074](#cargo-notice-074) |
| crc32fast | 1.5.2 | [MIT](#license-mit) | [N075](#cargo-notice-075) |
| cron | 0.17.0 | [MIT](#license-mit) | [N076](#cargo-notice-076) |
| crossbeam-channel | 0.5.17 | [MIT](#license-mit) | [N077](#cargo-notice-077), [N078](#cargo-notice-078) |
| crossbeam-deque | 0.8.8 | [MIT](#license-mit) | [N077](#cargo-notice-077) |
| crossbeam-epoch | 0.9.21 | [MIT](#license-mit) | [N077](#cargo-notice-077) |
| crossbeam-queue | 0.3.12 | [MIT](#license-mit) | [N077](#cargo-notice-077) |
| crossbeam-utils | 0.8.21 | [MIT](#license-mit) | [N077](#cargo-notice-077) |
| crypto-common | 0.1.7 | [MIT](#license-mit) | [N079](#cargo-notice-079) |
| crypto-common | 0.2.2 | [MIT](#license-mit) | [N080](#cargo-notice-080) |
| ctor | 1.0.13 | [MIT](#license-mit) | [N081](#cargo-notice-081) |
| ctutils | 0.4.2 | [MIT](#license-mit) | [N082](#cargo-notice-082) |
| data-encoding | 2.9.0 | [MIT](#license-mit) | [N083](#cargo-notice-083) |
| data-url | 0.3.2 | [MIT](#license-mit) | [N084](#cargo-notice-084) |
| deranged | 0.5.5 | [MIT](#license-mit) | [N085](#cargo-notice-085), [N086](#cargo-notice-086) |
| derive_more | 2.1.1 | [MIT](#license-mit) | [N087](#cargo-notice-087) |
| digest | 0.10.7 | [MIT](#license-mit) | [N088](#cargo-notice-088) |
| digest | 0.11.3 | [MIT](#license-mit) | [N089](#cargo-notice-089) |
| dirs | 5.0.1 | [MIT](#license-mit) | [N090](#cargo-notice-090) |
| dirs | 7.0.0 | [MIT](#license-mit) | [N090](#cargo-notice-090) |
| dirs-sys | 0.4.1 | [MIT](#license-mit) | [N090](#cargo-notice-090) |
| dirs-sys | 0.5.0 | [MIT](#license-mit) | [N090](#cargo-notice-090) |
| dispatch2 | 0.3.1 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| dlib | 0.5.3 | [MIT](#license-mit) | [N091](#cargo-notice-091) |
| downcast-rs | 1.2.1 | [MIT](#license-mit) | [N092](#cargo-notice-092) |
| dunce | 1.0.5 | [Apache-2.0](#license-apache) | [N064](#cargo-notice-064) |
| dyn-clone | 1.0.20 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| either | 1.15.0 | [MIT](#license-mit) | [N093](#cargo-notice-093) |
| encoding_rs | 0.8.35 | BSD-3-Clause AND [MIT](#license-mit) | [N094](#cargo-notice-094), [N095](#cargo-notice-095), [N096](#cargo-notice-096), [T003](#cargo-license-text-003) |
| endi | 1.1.1 | [MIT](#license-mit) | [N097](#cargo-notice-097) |
| enum-iterator | 2.3.0 | 0BSD | [N098](#cargo-notice-098), [T001](#cargo-license-text-001) |
| enumflags2 | 0.7.12 | [MIT](#license-mit) | [N099](#cargo-notice-099), [N100](#cargo-notice-100) |
| equivalent | 1.0.2 | [MIT](#license-mit) | [N101](#cargo-notice-101) |
| errno | 0.3.14 | [MIT](#license-mit) | [N102](#cargo-notice-102) |
| etagere | 0.2.15 | [MIT](#license-mit) | [N103](#cargo-notice-103), [N104](#cargo-notice-104) |
| euclid | 0.22.14 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N066](#cargo-notice-066) |
| event-listener | 5.4.1 | [MIT](#license-mit) | [N022](#cargo-notice-022) |
| event-listener-strategy | 0.5.4 | [MIT](#license-mit) | [N023](#cargo-notice-023) |
| exr | 1.74.2 | BSD-3-Clause | [N105](#cargo-notice-105) |
| fastrand | 2.5.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| fax | 0.2.7 | [MIT](#license-mit) | [N106](#cargo-notice-106) |
| fdeflate | 0.3.7 | [MIT](#license-mit) | [N107](#cargo-notice-107) |
| filedescriptor | 0.8.3 | [MIT](#license-mit) | [N108](#cargo-notice-108) |
| flate2 | 1.1.10 | [MIT](#license-mit) | [N109](#cargo-notice-109) |
| float-cmp | 0.9.0 | [MIT](#license-mit) | [N110](#cargo-notice-110) |
| float-ord | 0.3.2 | [MIT](#license-mit) | [N111](#cargo-notice-111) |
| float_next_after | 1.0.0 | [MIT](#license-mit) | [N112](#cargo-notice-112) |
| fluent-uri | 0.1.4 | [MIT](#license-mit) | [N113](#cargo-notice-113) |
| flume | 0.12.0 | [MIT](#license-mit) | [N114](#cargo-notice-114) |
| fnv | 1.0.7 | [MIT](#license-mit) | [N115](#cargo-notice-115) |
| foldhash | 0.2.0 | Zlib | [N116](#cargo-notice-116), [T004](#cargo-license-text-004) |
| font-types | 0.11.3 | [MIT](#license-mit) | [N117](#cargo-notice-117), [N118](#cargo-notice-118) |
| font-types | 0.12.5 | [MIT](#license-mit) | [N119](#cargo-notice-119), [N120](#cargo-notice-120) |
| fontconfig-parser | 0.5.8 | [MIT](#license-mit) | [N121](#cargo-notice-121) |
| fontdb | 0.23.0 | [MIT](#license-mit) | [N122](#cargo-notice-122) |
| foreign-types | 0.3.2 | [MIT](#license-mit) | [N123](#cargo-notice-123) |
| foreign-types | 0.5.0 | [MIT](#license-mit) | [N123](#cargo-notice-123) |
| foreign-types-shared | 0.1.1 | [MIT](#license-mit) | [N123](#cargo-notice-123) |
| foreign-types-shared | 0.3.1 | [MIT](#license-mit) | [N123](#cargo-notice-123) |
| form_urlencoded | 1.2.3 | [MIT](#license-mit) | [N124](#cargo-notice-124) |
| freetype-sys | 0.20.1 | [MIT](#license-mit) | [N125](#cargo-notice-125), [N126](#cargo-notice-126), [N127](#cargo-notice-127) |
| futf | 0.1.5 | [MIT](#license-mit) | [N128](#cargo-notice-128) |
| futures | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-channel | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-core | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-executor | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-intrusive | 0.5.0 | [MIT](#license-mit) | [N130](#cargo-notice-130) |
| futures-io | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-lite | 2.6.1 | [MIT](#license-mit) | [N025](#cargo-notice-025) |
| futures-sink | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-task | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| futures-util | 0.3.34 | [MIT](#license-mit) | [N129](#cargo-notice-129) |
| generic-array | 0.14.7 | [MIT](#license-mit) | [N131](#cargo-notice-131) |
| gethostname | 1.1.0 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| getrandom | 0.2.16 | [MIT](#license-mit) | [N132](#cargo-notice-132) |
| getrandom | 0.3.4 | [MIT](#license-mit) | [N133](#cargo-notice-133) |
| getrandom | 0.4.2 | [MIT](#license-mit) | [N134](#cargo-notice-134) |
| gif | 0.13.3 | [MIT](#license-mit) | [N135](#cargo-notice-135) |
| gif | 0.14.2 | [MIT](#license-mit) | [N135](#cargo-notice-135) |
| gimli | 0.34.0 | [MIT](#license-mit) | [N136](#cargo-notice-136) |
| globset | 0.4.19 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N008](#cargo-notice-008) |
| glow | 0.17.0 | [MIT](#license-mit) | [N137](#cargo-notice-137) |
| gpu-allocator | 0.28.0 | [MIT](#license-mit) | [N138](#cargo-notice-138), [N139](#cargo-notice-139) |
| gpui-base | 0.10.0 | [Apache-2.0](#license-apache) | [N140](#cargo-notice-140) |
| gpui-component | 0.10.0 | [Apache-2.0](#license-apache) | [N140](#cargo-notice-140) |
| gpui-kit | 0.10.0 | [Apache-2.0](#license-apache) | [N140](#cargo-notice-140) |
| gpui-kit-assets | 0.10.0 | [Apache-2.0](#license-apache) | [N141](#cargo-notice-141), [N140](#cargo-notice-140) |
| gpui-pre | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-apple | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-collections | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-http-client | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-linux | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-macos | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-platform | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-refineable | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-scheduler | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-shared-string | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-sum-tree | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-util | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-wgpu | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-windows | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| gpui-pre-ztracing | 0.3.12 | [Apache-2.0](#license-apache) | [N142](#cargo-notice-142) |
| h2 | 0.4.20 | [MIT](#license-mit) | [N143](#cargo-notice-143) |
| half | 2.7.1 | [MIT](#license-mit) | [N144](#cargo-notice-144) |
| harfrust | 0.5.2 | [MIT](#license-mit) | [N145](#cargo-notice-145), [N146](#cargo-notice-146) |
| hash32 | 0.3.1 | [MIT](#license-mit) | [N147](#cargo-notice-147) |
| hashbrown | 0.14.5 | [MIT](#license-mit) | [N062](#cargo-notice-062) |
| hashbrown | 0.16.1 | [MIT](#license-mit) | [N062](#cargo-notice-062) |
| hashbrown | 0.17.1 | [MIT](#license-mit) | [N062](#cargo-notice-062) |
| hashlink | 0.11.1 | [MIT](#license-mit) | [N148](#cargo-notice-148) |
| heapless | 0.9.3 | [MIT](#license-mit) | [N149](#cargo-notice-149) |
| hex | 0.4.3 | [MIT](#license-mit) | [N150](#cargo-notice-150) |
| hkdf | 0.12.4 | [MIT](#license-mit) | [N151](#cargo-notice-151) |
| hkdf | 0.13.0 | [MIT](#license-mit) | [N151](#cargo-notice-151) |
| hmac | 0.12.1 | [MIT](#license-mit) | [N088](#cargo-notice-088) |
| hmac | 0.13.0 | [MIT](#license-mit) | [N088](#cargo-notice-088) |
| html5ever | 0.27.0 | [MIT](#license-mit) | [N152](#cargo-notice-152) |
| http | 1.4.0 | [MIT](#license-mit) | [N153](#cargo-notice-153), [N154](#cargo-notice-154) |
| http-body | 1.0.1 | [MIT](#license-mit) | [N155](#cargo-notice-155) |
| http-body-util | 0.1.3 | [MIT](#license-mit) | [N156](#cargo-notice-156) |
| httparse | 1.10.1 | [MIT](#license-mit) | [N157](#cargo-notice-157) |
| httpdate | 1.0.3 | [MIT](#license-mit) | [N158](#cargo-notice-158) |
| hybrid-array | 0.4.10 | [MIT](#license-mit) | [N057](#cargo-notice-057) |
| hyper | 1.12.0 | [MIT](#license-mit) | [N159](#cargo-notice-159) |
| hyper-rustls | 0.27.9 | [MIT](#license-mit) | [N160](#cargo-notice-160), [N161](#cargo-notice-161), [T005](#cargo-license-text-005) |
| hyper-timeout | 0.5.2 | [MIT](#license-mit) | [N162](#cargo-notice-162) |
| hyper-util | 0.1.18 | [MIT](#license-mit) | [N163](#cargo-notice-163) |
| iana-time-zone | 0.1.64 | [MIT](#license-mit) | [N164](#cargo-notice-164), [N165](#cargo-notice-165) |
| icu_collections | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_locale_core | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_normalizer | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_properties | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_properties_data | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_provider | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_segmenter | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 | [N166](#cargo-notice-166) |
| idna | 1.1.0 | [MIT](#license-mit) | [N084](#cargo-notice-084) |
| idna_adapter | 1.2.1 | [MIT](#license-mit) | [N167](#cargo-notice-167) |
| image | 0.25.10 | [MIT](#license-mit) | [N107](#cargo-notice-107) |
| image-webp | 0.2.4 | [MIT](#license-mit) | [N168](#cargo-notice-168) |
| imagesize | 0.13.0 | [MIT](#license-mit) | [N169](#cargo-notice-169) |
| imagesize | 0.14.0 | [MIT](#license-mit) | [N169](#cargo-notice-169) |
| indexmap | 2.14.2 | [MIT](#license-mit) | [N170](#cargo-notice-170) |
| inotify | 0.11.5 | ISC | [N171](#cargo-notice-171), [T005](#cargo-license-text-005) |
| inotify-sys | 0.1.8 | ISC | [N171](#cargo-notice-171), [T005](#cargo-license-text-005) |
| inout | 0.1.4 | [MIT](#license-mit) | [N172](#cargo-notice-172) |
| inout | 0.2.5 | [MIT](#license-mit) | [N173](#cargo-notice-173) |
| instant | 0.1.13 | BSD-3-Clause | [N174](#cargo-notice-174), [N175](#cargo-notice-175), [T006](#cargo-license-text-006) |
| inventory | 0.3.25 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| ipnet | 2.12.0 | [MIT](#license-mit) | [N176](#cargo-notice-176) |
| iri-string | 0.7.12 | [MIT](#license-mit) | [N177](#cargo-notice-177) |
| is-docker | 0.2.0 | [MIT](#license-mit) | [N178](#cargo-notice-178) |
| is-wsl | 0.4.0 | [MIT](#license-mit) | [N178](#cargo-notice-178) |
| itertools | 0.13.0 | [MIT](#license-mit) | [N093](#cargo-notice-093) |
| itertools | 0.14.0 | [MIT](#license-mit) | [N093](#cargo-notice-093) |
| itoa | 1.0.15 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| keyring | 4.2.0 | [MIT](#license-mit) | [N011](#cargo-notice-011) |
| keyring-core | 1.0.1 | [MIT](#license-mit) | [N011](#cargo-notice-011) |
| khronos-egl | 6.0.0 | [MIT](#license-mit) | [N179](#cargo-notice-179) |
| kurbo | 0.11.3 | [MIT](#license-mit) | [N180](#cargo-notice-180) |
| kurbo | 0.13.1 | [MIT](#license-mit) | [N180](#cargo-notice-180) |
| lalrpop-util | 0.23.2 | [MIT](#license-mit) | [N181](#cargo-notice-181) |
| lazy_static | 1.5.0 | [MIT](#license-mit) | [N182](#cargo-notice-182) |
| lebe | 0.5.3 | BSD-3-Clause | [N183](#cargo-notice-183), [T003](#cargo-license-text-003) |
| libc | 0.2.186 | [MIT](#license-mit) | [N184](#cargo-notice-184) |
| libloading | 0.8.9 | ISC | [N185](#cargo-notice-185), [T005](#cargo-license-text-005) |
| libm | 0.2.16 | [MIT](#license-mit) | [N186](#cargo-notice-186) |
| libsqlite3-sys | 0.30.1 | [MIT](#license-mit) | [N187](#cargo-notice-187), [N188](#cargo-notice-188), [T007](#cargo-license-text-007) |
| linebender_resource_handle | 0.1.1 | [MIT](#license-mit) | [N189](#cargo-notice-189) |
| link-section | 0.19.3 | [MIT](#license-mit) | [N081](#cargo-notice-081) |
| linux-raw-sys | 0.12.1 | [MIT](#license-mit) | [N190](#cargo-notice-190) |
| litemap | 0.8.1 | Unicode-3.0 | [N166](#cargo-notice-166) |
| lock_api | 0.4.14 | [MIT](#license-mit) | [N191](#cargo-notice-191) |
| log | 0.4.34 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| logos | 0.16.1 | [MIT](#license-mit) | [N192](#cargo-notice-192), [N193](#cargo-notice-193) |
| lsp-types | 0.97.0 | [MIT](#license-mit) | [N194](#cargo-notice-194) |
| lyon | 1.0.19 | [MIT](#license-mit) | [N195](#cargo-notice-195), [N196](#cargo-notice-196) |
| lyon_algorithms | 1.0.22 | [MIT](#license-mit) | [N195](#cargo-notice-195), [N196](#cargo-notice-196) |
| lyon_geom | 1.0.20 | [MIT](#license-mit) | [N195](#cargo-notice-195), [N196](#cargo-notice-196) |
| lyon_path | 1.0.19 | [MIT](#license-mit) | [N195](#cargo-notice-195), [N196](#cargo-notice-196) |
| lyon_tessellation | 1.0.23 | [MIT](#license-mit) | [N195](#cargo-notice-195), [N196](#cargo-notice-196) |
| mac | 0.1.1 | [MIT](#license-mit) | [N197](#cargo-notice-197) |
| mach2 | 0.6.0 | [MIT](#license-mit) | [N198](#cargo-notice-198), [N199](#cargo-notice-199), [T002](#cargo-license-text-002) |
| markdown | 1.0.0 | [MIT](#license-mit) | [N200](#cargo-notice-200) |
| markup5ever | 0.12.1 | [MIT](#license-mit) | [N152](#cargo-notice-152) |
| markup5ever_rcdom | 0.3.0 | [MIT](#license-mit) | [N152](#cargo-notice-152), [N201](#cargo-notice-201), [N202](#cargo-notice-202), [N203](#cargo-notice-203) |
| matchers | 0.2.0 | [MIT](#license-mit) | [N204](#cargo-notice-204) |
| matchit | 0.8.4 | BSD-3-Clause AND [MIT](#license-mit) | [N205](#cargo-notice-205), [N206](#cargo-notice-206), [T003](#cargo-license-text-003) |
| md-5 | 0.10.6 | [MIT](#license-mit) | [N207](#cargo-notice-207) |
| memchr | 2.7.6 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N008](#cargo-notice-008) |
| memmap2 | 0.9.11 | [MIT](#license-mit) | [N208](#cargo-notice-208) |
| mime | 0.3.17 | [MIT](#license-mit) | [N209](#cargo-notice-209) |
| miniz_oxide | 0.8.9 | [MIT](#license-mit) | [N210](#cargo-notice-210), [N211](#cargo-notice-211) |
| miniz_oxide | 0.9.1 | [MIT](#license-mit) | [N210](#cargo-notice-210), [N211](#cargo-notice-211) |
| mio | 1.2.0 | [MIT](#license-mit) | [N212](#cargo-notice-212) |
| moxcms | 0.8.1 | [Apache-2.0](#license-apache) | [N213](#cargo-notice-213), [N214](#cargo-notice-214), [T003](#cargo-license-text-003) |
| naga | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| naga-types | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| native-tls | 0.2.14 | [MIT](#license-mit) | [N216](#cargo-notice-216) |
| new_debug_unreachable | 1.0.6 | [MIT](#license-mit) | [N217](#cargo-notice-217) |
| nix | 0.32.0 | [MIT](#license-mit) | [N218](#cargo-notice-218) |
| notify | 8.2.1 | CC0-1.0 | [N219](#cargo-notice-219) |
| notify-rust | 4.18.2 | [MIT](#license-mit) | [N220](#cargo-notice-220) |
| notify-types | 2.2.0 | [MIT](#license-mit) | [N221](#cargo-notice-221), [N222](#cargo-notice-222) |
| nu-ansi-term | 0.50.3 | [MIT](#license-mit) | [N223](#cargo-notice-223) |
| num | 0.4.3 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-bigint | 0.4.8 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-bigint-dig | 0.9.1 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-complex | 0.4.6 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-conv | 0.1.0 | [MIT](#license-mit) | [N224](#cargo-notice-224), [N225](#cargo-notice-225) |
| num-integer | 0.1.47 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-iter | 0.1.46 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-rational | 0.4.2 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num-traits | 0.2.19 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| num_cpus | 1.17.0 | [MIT](#license-mit) | [N157](#cargo-notice-157) |
| objc-sys | 0.3.5 | [MIT](#license-mit) | [N226](#cargo-notice-226) |
| objc2 | 0.5.2 | [MIT](#license-mit) | [N226](#cargo-notice-226) |
| objc2 | 0.6.4 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-app-kit | 0.2.2 | [MIT](#license-mit) | [N226](#cargo-notice-226) |
| objc2-app-kit | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-cloud-kit | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-data | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-foundation | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-graphics | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-image | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-services | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-text | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-core-video | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-encode | 4.1.0 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-foundation | 0.2.2 | [MIT](#license-mit) | [N226](#cargo-notice-226) |
| objc2-foundation | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-metal | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-quartz-core | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-security | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-uniform-type-identifiers | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| objc2-user-notifications | 0.3.2 | [MIT](#license-mit) | [N043](#cargo-notice-043) |
| object | 0.40.0 | [MIT](#license-mit) | [N227](#cargo-notice-227) |
| once_cell | 1.21.4 | [MIT](#license-mit) | [N228](#cargo-notice-228) |
| oo7 | 0.6.0 | [MIT](#license-mit) | [N229](#cargo-notice-229) |
| open | 5.4.5 | [MIT](#license-mit) | [N230](#cargo-notice-230) |
| openssl | 0.10.75 | [Apache-2.0](#license-apache) | [N231](#cargo-notice-231), [N232](#cargo-notice-232) |
| openssl-probe | 0.1.6 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| openssl-probe | 0.2.1 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| openssl-sys | 0.9.111 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| option-ext | 0.2.0 | MPL-2.0 | [N233](#cargo-notice-233) |
| ordered-float | 5.5.0 | [MIT](#license-mit) | [N217](#cargo-notice-217) |
| ordered-stream | 0.2.0 | [MIT](#license-mit) | [N234](#cargo-notice-234) |
| parking | 2.2.1 | [MIT](#license-mit) | [N235](#cargo-notice-235) |
| parking_lot | 0.12.5 | [MIT](#license-mit) | [N191](#cargo-notice-191) |
| parking_lot_core | 0.9.12 | [MIT](#license-mit) | [N191](#cargo-notice-191) |
| pathfinder_geometry | 0.5.1 | [MIT](#license-mit) | [N236](#cargo-notice-236) |
| pathfinder_simd | 0.5.6 | [MIT](#license-mit) | [N182](#cargo-notice-182) |
| pbkdf2 | 0.12.2 | [MIT](#license-mit) | [N237](#cargo-notice-237) |
| percent-encoding | 2.3.2 | [MIT](#license-mit) | [N084](#cargo-notice-084) |
| phf | 0.11.3 | [MIT](#license-mit) | [N238](#cargo-notice-238) |
| phf | 0.13.1 | [MIT](#license-mit) | [N238](#cargo-notice-238) |
| phf_shared | 0.11.3 | [MIT](#license-mit) | [N238](#cargo-notice-238) |
| phf_shared | 0.13.1 | [MIT](#license-mit) | [N238](#cargo-notice-238) |
| pico-args | 0.5.0 | [MIT](#license-mit) | [N239](#cargo-notice-239) |
| pin-project | 1.1.13 | [MIT](#license-mit) | [N044](#cargo-notice-044) |
| pin-project-lite | 0.2.16 | [MIT](#license-mit) | [N044](#cargo-notice-044) |
| piper | 0.2.5 | [MIT](#license-mit) | [N022](#cargo-notice-022) |
| png | 0.17.16 | [MIT](#license-mit) | [N135](#cargo-notice-135) |
| png | 0.18.1 | [MIT](#license-mit) | [N135](#cargo-notice-135) |
| polling | 3.11.0 | [MIT](#license-mit) | [N022](#cargo-notice-022) |
| pollster | 0.4.0 | [MIT](#license-mit) | [N240](#cargo-notice-240) |
| polycool | 0.4.0 | [MIT](#license-mit) | [N180](#cargo-notice-180) |
| potential_utf | 0.1.4 | Unicode-3.0 | [N166](#cargo-notice-166) |
| powerfmt | 0.2.0 | [MIT](#license-mit) | [N241](#cargo-notice-241), [N242](#cargo-notice-242) |
| ppv-lite86 | 0.2.21 | [MIT](#license-mit) | [N243](#cargo-notice-243), [N244](#cargo-notice-244) |
| precomputed-hash | 0.1.1 | [MIT](#license-mit) | [N245](#cargo-notice-245) |
| presser | 0.3.1 | [MIT](#license-mit) | [N246](#cargo-notice-246) |
| proc-macro2 | 1.0.103 | [MIT](#license-mit) | [N247](#cargo-notice-247) |
| profiling | 1.0.18 | [MIT](#license-mit) | [N248](#cargo-notice-248), [N249](#cargo-notice-249) |
| prost | 0.14.6 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| prost-types | 0.14.6 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| pulp | 0.22.3 | [MIT](#license-mit) | [N250](#cargo-notice-250) |
| pulp-wasm-simd-flag | 0.1.1 | [MIT](#license-mit) | [N250](#cargo-notice-250) |
| pxfm | 0.1.30 | [Apache-2.0](#license-apache) | [N213](#cargo-notice-213), [N214](#cargo-notice-214), [T003](#cargo-license-text-003) |
| qoi | 0.4.1 | [MIT](#license-mit) | [N251](#cargo-notice-251) |
| quick-error | 2.0.1 | [MIT](#license-mit) | [N252](#cargo-notice-252) |
| quote | 1.0.47 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| rand | 0.9.2 | [MIT](#license-mit) | [N253](#cargo-notice-253), [N254](#cargo-notice-254) |
| rand | 0.10.3 | [MIT](#license-mit) | [N253](#cargo-notice-253), [N254](#cargo-notice-254) |
| rand_chacha | 0.9.0 | [MIT](#license-mit) | [N253](#cargo-notice-253), [N254](#cargo-notice-254) |
| rand_core | 0.9.3 | [MIT](#license-mit) | [N253](#cargo-notice-253), [N254](#cargo-notice-254) |
| rand_core | 0.10.1 | [MIT](#license-mit) | [N255](#cargo-notice-255), [N256](#cargo-notice-256) |
| rangemap | 1.8.0 | [MIT](#license-mit) | [N257](#cargo-notice-257), [N258](#cargo-notice-258) |
| raw-cpuid | 11.6.0 | [MIT](#license-mit) | [N259](#cargo-notice-259), [N260](#cargo-notice-260) |
| raw-window-handle | 0.6.2 | [MIT](#license-mit) | [N261](#cargo-notice-261), [N262](#cargo-notice-262) |
| rayon | 1.12.0 | [MIT](#license-mit) | [N182](#cargo-notice-182) |
| rayon-core | 1.13.0 | [MIT](#license-mit) | [N182](#cargo-notice-182) |
| read-fonts | 0.37.0 | [MIT](#license-mit) | [N117](#cargo-notice-117), [N118](#cargo-notice-118) |
| read-fonts | 0.41.0 | [MIT](#license-mit) | [N119](#cargo-notice-119), [N120](#cargo-notice-120) |
| reborrow | 0.5.5 | [MIT](#license-mit) | [N263](#cargo-notice-263) |
| ref-cast | 1.0.27 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| regex | 1.12.2 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| regex-automata | 0.4.13 | [MIT](#license-mit) | [N040](#cargo-notice-040) |
| regex-syntax | 0.8.8 | [MIT](#license-mit) | [N040](#cargo-notice-040), [N264](#cargo-notice-264) |
| renderdoc-sys | 1.1.0 | [MIT](#license-mit) | [N265](#cargo-notice-265) |
| reqwest | 0.13.5 | [MIT](#license-mit) | [N266](#cargo-notice-266), [N267](#cargo-notice-267) |
| resvg | 0.45.1 | [MIT](#license-mit) | [N268](#cargo-notice-268) |
| resvg | 0.46.0 | [MIT](#license-mit) | [N268](#cargo-notice-268) |
| rgb | 0.8.53 | [MIT](#license-mit) | [N269](#cargo-notice-269) |
| ring | 0.17.14 | [Apache-2.0](#license-apache) AND ISC | [N270](#cargo-notice-270), [N271](#cargo-notice-271), [N272](#cargo-notice-272), [N058](#cargo-notice-058), [N273](#cargo-notice-273), [N274](#cargo-notice-274), [T005](#cargo-license-text-005) |
| ropey | 2.0.0-beta.1 | [MIT](#license-mit) | [N275](#cargo-notice-275) |
| roxmltree | 0.20.0 | [MIT](#license-mit) | [N276](#cargo-notice-276) |
| roxmltree | 0.21.2 | [MIT](#license-mit) | [N276](#cargo-notice-276) |
| rust-embed | 8.13.0 | [MIT](#license-mit) | [N277](#cargo-notice-277) |
| rust-embed-utils | 8.13.0 | [MIT](#license-mit) | [N277](#cargo-notice-277) |
| rust-i18n | 4.2.4 | [MIT](#license-mit) | [N278](#cargo-notice-278) |
| rust-i18n-support | 4.2.4 | [MIT](#license-mit) | [N279](#cargo-notice-279), [N278](#cargo-notice-278) |
| rust_decimal | 1.43.0 | [MIT](#license-mit) | [N280](#cargo-notice-280) |
| rustc-demangle | 0.1.28 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| rustc-hash | 1.1.0 | [MIT](#license-mit) | [N281](#cargo-notice-281) |
| rustc-hash | 2.1.2 | [MIT](#license-mit) | [N281](#cargo-notice-281) |
| rustix | 1.1.6 | [MIT](#license-mit) | [N282](#cargo-notice-282) |
| rustls | 0.23.39 | [MIT](#license-mit) | [N160](#cargo-notice-160), [N161](#cargo-notice-161), [T005](#cargo-license-text-005) |
| rustls-native-certs | 0.8.3 | [MIT](#license-mit) | [N283](#cargo-notice-283), [N160](#cargo-notice-160), [N161](#cargo-notice-161), [T005](#cargo-license-text-005) |
| rustls-pki-types | 1.14.1 | [MIT](#license-mit) | [N284](#cargo-notice-284), [N285](#cargo-notice-285) |
| rustls-platform-verifier | 0.6.2 | [MIT](#license-mit) | [N286](#cargo-notice-286) |
| rustls-webpki | 0.103.13 | ISC | [N287](#cargo-notice-287), [T008](#cargo-license-text-008) |
| rustybuzz | 0.20.1 | [MIT](#license-mit) | [N146](#cargo-notice-146), [N288](#cargo-notice-288) |
| ryu | 1.0.20 | [Apache-2.0](#license-apache) | [N063](#cargo-notice-063), [N289](#cargo-notice-289) |
| same-file | 1.0.6 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N290](#cargo-notice-290) |
| schannel | 0.1.28 | [MIT](#license-mit) | [N291](#cargo-notice-291) |
| schemars | 1.2.3 | [MIT](#license-mit) | [N292](#cargo-notice-292) |
| scoped-tls | 1.0.1 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| scopeguard | 1.2.0 | [MIT](#license-mit) | [N293](#cargo-notice-293) |
| seahash | 4.1.0 | [MIT](#license-mit) | [N294](#cargo-notice-294) |
| secret-service | 5.2.0 | [MIT](#license-mit) | [N295](#cargo-notice-295) |
| security-framework | 2.11.1 | [MIT](#license-mit) | [N296](#cargo-notice-296), [N297](#cargo-notice-297) |
| security-framework | 3.7.0 | [MIT](#license-mit) | [N296](#cargo-notice-296), [N297](#cargo-notice-297) |
| security-framework-sys | 2.17.0 | [MIT](#license-mit) | [N296](#cargo-notice-296) |
| self_cell | 1.3.0 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| semver | 1.0.23 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| serde | 1.0.229 | [MIT](#license-mit) | [N298](#cargo-notice-298) |
| serde_bytes | 0.11.19 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| serde_core | 1.0.229 | [MIT](#license-mit) | [N298](#cargo-notice-298) |
| serde_json | 1.0.154 | [MIT](#license-mit) | [N168](#cargo-notice-168) |
| serde_spanned | 1.1.3 | [MIT](#license-mit) | [N299](#cargo-notice-299) |
| serde_urlencoded | 0.7.1 | [MIT](#license-mit) | [N300](#cargo-notice-300) |
| sha1 | 0.11.0 | [MIT](#license-mit) | [N301](#cargo-notice-301) |
| sha1_smol | 1.0.1 | BSD-3-Clause | [N302](#cargo-notice-302), [N303](#cargo-notice-303) |
| sha2 | 0.10.9 | [MIT](#license-mit) | [N207](#cargo-notice-207) |
| sha2 | 0.11.0 | [MIT](#license-mit) | [N301](#cargo-notice-301) |
| sharded-slab | 0.1.7 | [MIT](#license-mit) | [N204](#cargo-notice-204) |
| signal-hook-registry | 1.4.7 | [MIT](#license-mit) | [N304](#cargo-notice-304) |
| simd-adler32 | 0.3.10 | [MIT](#license-mit) | [N305](#cargo-notice-305) |
| similar | 2.7.0 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| simplecss | 0.2.2 | [MIT](#license-mit) | [N306](#cargo-notice-306), [N307](#cargo-notice-307) |
| siphasher | 1.0.1 | [MIT](#license-mit) | [N308](#cargo-notice-308) |
| skrifa | 0.40.0 | [MIT](#license-mit) | [N117](#cargo-notice-117), [N118](#cargo-notice-118) |
| skrifa | 0.44.0 | [MIT](#license-mit) | [N119](#cargo-notice-119), [N120](#cargo-notice-120) |
| slab | 0.4.11 | [MIT](#license-mit) | [N309](#cargo-notice-309) |
| slotmap | 1.1.1 | Zlib | [N310](#cargo-notice-310), [T004](#cargo-license-text-004) |
| smallvec | 1.16.4 | [MIT](#license-mit) | [N311](#cargo-notice-311) |
| smol | 2.0.2 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| smol_str | 0.3.7 | [MIT](#license-mit) | [N312](#cargo-notice-312) |
| socket2 | 0.6.3 | [MIT](#license-mit) | [N033](#cargo-notice-033) |
| spin | 0.9.8 | [MIT](#license-mit) | [N313](#cargo-notice-313) |
| spin | 0.10.1 | [MIT](#license-mit) | [N313](#cargo-notice-313) |
| spirv | 0.4.0+sdk-1.4.341.0 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| sqlx | 0.9.1 | [MIT](#license-mit) | [N314](#cargo-notice-314) |
| sqlx-core | 0.9.1 | [MIT](#license-mit) | [N314](#cargo-notice-314) |
| sqlx-sqlite | 0.9.1 | [MIT](#license-mit) | [N314](#cargo-notice-314) |
| stable_deref_trait | 1.2.1 | [MIT](#license-mit) | [N315](#cargo-notice-315) |
| static_assertions | 1.1.0 | [MIT](#license-mit) | [N316](#cargo-notice-316) |
| str_indices | 0.4.4 | [MIT](#license-mit) | [N317](#cargo-notice-317) |
| strict-num | 0.1.1 | [MIT](#license-mit) | [N318](#cargo-notice-318) |
| string_cache | 0.8.9 | [MIT](#license-mit) | [N066](#cargo-notice-066) |
| strum | 0.28.0 | [MIT](#license-mit) | [N319](#cargo-notice-319) |
| subtle | 2.6.1 | BSD-3-Clause | [N320](#cargo-notice-320), [T003](#cargo-license-text-003) |
| svg_fmt | 0.4.5 | [MIT](#license-mit) | [N321](#cargo-notice-321) |
| svgtypes | 0.15.3 | [MIT](#license-mit) | [N322](#cargo-notice-322), [N276](#cargo-notice-276) |
| svgtypes | 0.16.1 | [MIT](#license-mit) | [N322](#cargo-notice-322), [N276](#cargo-notice-276) |
| swash | 0.2.10 | [MIT](#license-mit) | [N323](#cargo-notice-323) |
| symlink | 0.1.0 | [MIT](#license-mit) | [N324](#cargo-notice-324), [N325](#cargo-notice-325) |
| syn | 3.0.6 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| sync_wrapper | 1.0.2 | [Apache-2.0](#license-apache) | [N063](#cargo-notice-063) |
| sys-locale | 0.3.2 | [MIT](#license-mit) | [N326](#cargo-notice-326) |
| system-configuration | 0.6.1 | [MIT](#license-mit) | [N327](#cargo-notice-327) |
| system-configuration-sys | 0.6.0 | [MIT](#license-mit) | [N327](#cargo-notice-327) |
| taffy | 0.15.1 | [MIT](#license-mit) | [N328](#cargo-notice-328) |
| tempfile | 3.27.0 | [MIT](#license-mit) | [N329](#cargo-notice-329) |
| tendril | 0.4.3 | [MIT](#license-mit) | [N128](#cargo-notice-128) |
| thiserror | 1.0.69 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| thiserror | 2.0.21 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| thread_local | 1.1.9 | [MIT](#license-mit) | [N191](#cargo-notice-191) |
| tiff | 0.11.3 | [MIT](#license-mit) | [N330](#cargo-notice-330) |
| time | 0.3.44 | [MIT](#license-mit) | [N331](#cargo-notice-331) |
| time-core | 0.1.6 | [MIT](#license-mit) | [N331](#cargo-notice-331) |
| tiny-skia | 0.11.4 | BSD-3-Clause | [N332](#cargo-notice-332), [T009](#cargo-license-text-009) |
| tiny-skia-path | 0.11.4 | BSD-3-Clause | [N332](#cargo-notice-332), [T009](#cargo-license-text-009) |
| tinystr | 0.8.5 | Unicode-3.0 | [N166](#cargo-notice-166) |
| tinyvec | 1.10.0 | [MIT](#license-mit) | [N048](#cargo-notice-048) |
| tinyvec_macros | 0.1.1 | [MIT](#license-mit) | [N333](#cargo-notice-333), [N334](#cargo-notice-334) |
| tokio | 1.54.1 | [MIT](#license-mit) | [N335](#cargo-notice-335) |
| tokio-native-tls | 0.3.1 | [MIT](#license-mit) | [N336](#cargo-notice-336) |
| tokio-rustls | 0.26.4 | [MIT](#license-mit) | [N337](#cargo-notice-337), [N338](#cargo-notice-338) |
| tokio-stream | 0.1.19 | [MIT](#license-mit) | [N335](#cargo-notice-335) |
| tokio-tungstenite | 0.30.0 | [MIT](#license-mit) | [N339](#cargo-notice-339) |
| tokio-util | 0.7.18 | [MIT](#license-mit) | [N335](#cargo-notice-335) |
| toml | 1.2.1+spec-1.1.0 | [MIT](#license-mit) | [N299](#cargo-notice-299) |
| toml_datetime | 1.1.3+spec-1.1.0 | [MIT](#license-mit) | [N299](#cargo-notice-299) |
| toml_parser | 1.1.5+spec-1.1.0 | [MIT](#license-mit) | [N299](#cargo-notice-299) |
| toml_writer | 1.2.0+spec-1.1.0 | [MIT](#license-mit) | [N299](#cargo-notice-299) |
| tonic | 0.14.9 | [MIT](#license-mit) | [N340](#cargo-notice-340) |
| tonic-prost | 0.14.9 | [MIT](#license-mit) | [N340](#cargo-notice-340) |
| tower | 0.5.3 | [MIT](#license-mit) | [N341](#cargo-notice-341) |
| tower-http | 0.6.8 | [MIT](#license-mit) | [N342](#cargo-notice-342) |
| tower-layer | 0.3.3 | [MIT](#license-mit) | [N341](#cargo-notice-341) |
| tower-service | 0.3.3 | [MIT](#license-mit) | [N341](#cargo-notice-341) |
| tracing | 0.1.44 | [MIT](#license-mit) | [N336](#cargo-notice-336) |
| tracing-appender | 0.2.5 | [MIT](#license-mit) | [N336](#cargo-notice-336) |
| tracing-core | 0.1.36 | [MIT](#license-mit) | [N336](#cargo-notice-336), [N313](#cargo-notice-313) |
| tracing-log | 0.2.0 | [MIT](#license-mit) | [N336](#cargo-notice-336) |
| tracing-subscriber | 0.3.23 | [MIT](#license-mit) | [N336](#cargo-notice-336) |
| triomphe | 0.1.17 | [MIT](#license-mit) | [N343](#cargo-notice-343) |
| try-lock | 0.2.5 | [MIT](#license-mit) | [N344](#cargo-notice-344) |
| ttf-parser | 0.25.1 | [MIT](#license-mit) | [N276](#cargo-notice-276) |
| tungstenite | 0.30.0 | [MIT](#license-mit) | [N345](#cargo-notice-345) |
| typed-path | 0.13.0 | [MIT](#license-mit) | [N346](#cargo-notice-346) |
| typenum | 1.19.0 | [MIT](#license-mit) | [N347](#cargo-notice-347), [N348](#cargo-notice-348), [N349](#cargo-notice-349) |
| unicode-bidi | 0.3.18 | [MIT](#license-mit) | [N350](#cargo-notice-350), [N351](#cargo-notice-351), [N136](#cargo-notice-136) |
| unicode-bidi-mirroring | 0.4.0 | [MIT](#license-mit) | [N122](#cargo-notice-122) |
| unicode-ccc | 0.4.0 | [MIT](#license-mit) | [N122](#cargo-notice-122) |
| unicode-id | 0.3.7 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N136](#cargo-notice-136) |
| unicode-ident | 1.0.22 | [MIT](#license-mit) AND Unicode-3.0 | [N352](#cargo-notice-352) |
| unicode-linebreak | 0.1.5 | [Apache-2.0](#license-apache) | [N058](#cargo-notice-058) |
| unicode-properties | 0.1.4 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N136](#cargo-notice-136) |
| unicode-script | 0.5.8 | [MIT](#license-mit) | [N353](#cargo-notice-353), [N343](#cargo-notice-343) |
| unicode-segmentation | 1.13.3 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N136](#cargo-notice-136) |
| unicode-vo | 0.1.0 | [MIT](#license-mit) | [N307](#cargo-notice-307) |
| unicode-width | 0.2.2 | [MIT](#license-mit) | [N067](#cargo-notice-067), [N136](#cargo-notice-136) |
| untrusted | 0.9.0 | ISC | [N354](#cargo-notice-354), [T010](#cargo-license-text-010) |
| url | 2.5.9 | [MIT](#license-mit) | [N084](#cargo-notice-084) |
| usvg | 0.45.1 | [MIT](#license-mit) | [N268](#cargo-notice-268) |
| usvg | 0.46.0 | [MIT](#license-mit) | [N268](#cargo-notice-268) |
| utf-8 | 0.7.6 | [MIT](#license-mit) | [N355](#cargo-notice-355) |
| utf8_iter | 1.0.4 | [MIT](#license-mit) | [N356](#cargo-notice-356), [N095](#cargo-notice-095) |
| uuid | 1.29.3 | [MIT](#license-mit) | [N357](#cargo-notice-357) |
| waker-fn | 1.2.0 | [MIT](#license-mit) | [N021](#cargo-notice-021) |
| walkdir | 2.5.0 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N008](#cargo-notice-008) |
| want | 0.3.2 | [MIT](#license-mit) | [N358](#cargo-notice-358) |
| wayland-backend | 0.3.17 | [MIT](#license-mit) | [N359](#cargo-notice-359) |
| wayland-client | 0.31.15 | [MIT](#license-mit) | [N359](#cargo-notice-359) |
| wayland-cursor | 0.31.14 | [MIT](#license-mit) | [N359](#cargo-notice-359) |
| wayland-protocols | 0.32.13 | [MIT](#license-mit) | [N359](#cargo-notice-359), [N360](#cargo-notice-360), [N391](#cargo-notice-391), [N392](#cargo-notice-392), [N393](#cargo-notice-393), [N394](#cargo-notice-394), [N395](#cargo-notice-395), [N396](#cargo-notice-396), [N397](#cargo-notice-397), [N398](#cargo-notice-398), [N399](#cargo-notice-399), [N400](#cargo-notice-400), [N401](#cargo-notice-401), [N402](#cargo-notice-402), [N403](#cargo-notice-403), [N404](#cargo-notice-404), [N405](#cargo-notice-405), [N406](#cargo-notice-406), [N407](#cargo-notice-407), [N408](#cargo-notice-408), [N409](#cargo-notice-409), [N410](#cargo-notice-410), [N411](#cargo-notice-411), [N412](#cargo-notice-412), [N413](#cargo-notice-413), [N414](#cargo-notice-414), [N415](#cargo-notice-415), [N416](#cargo-notice-416), [N417](#cargo-notice-417), [N418](#cargo-notice-418), [N419](#cargo-notice-419), [N420](#cargo-notice-420), [N421](#cargo-notice-421), [N422](#cargo-notice-422), [N423](#cargo-notice-423), [N424](#cargo-notice-424), [N425](#cargo-notice-425), [N426](#cargo-notice-426), [N427](#cargo-notice-427), [N428](#cargo-notice-428), [N429](#cargo-notice-429), [N430](#cargo-notice-430), [N431](#cargo-notice-431), [N432](#cargo-notice-432), [N433](#cargo-notice-433), [N434](#cargo-notice-434), [N435](#cargo-notice-435), [N436](#cargo-notice-436), [N437](#cargo-notice-437) |
| wayland-protocols-plasma | 0.3.12 | [MIT](#license-mit) | [N359](#cargo-notice-359), [N361](#cargo-notice-361), [N064](#cargo-notice-064), [N362](#cargo-notice-362), [N363](#cargo-notice-363), [N364](#cargo-notice-364), [N438](#cargo-notice-438), [N439](#cargo-notice-439), [N440](#cargo-notice-440), [N441](#cargo-notice-441), [N442](#cargo-notice-442), [N443](#cargo-notice-443), [N444](#cargo-notice-444), [N445](#cargo-notice-445), [N446](#cargo-notice-446), [N447](#cargo-notice-447), [N448](#cargo-notice-448), [N449](#cargo-notice-449), [N450](#cargo-notice-450), [N451](#cargo-notice-451), [N452](#cargo-notice-452), [N453](#cargo-notice-453), [N454](#cargo-notice-454), [N455](#cargo-notice-455), [N456](#cargo-notice-456), [N457](#cargo-notice-457), [T003](#cargo-license-text-003) |
| wayland-protocols-wlr | 0.3.12 | [MIT](#license-mit) | [N359](#cargo-notice-359), [N458](#cargo-notice-458), [N459](#cargo-notice-459), [N460](#cargo-notice-460), [N461](#cargo-notice-461), [N462](#cargo-notice-462), [N463](#cargo-notice-463), [N464](#cargo-notice-464), [N465](#cargo-notice-465), [N466](#cargo-notice-466), [N467](#cargo-notice-467) |
| wayland-sys | 0.31.11 | [MIT](#license-mit) | [N359](#cargo-notice-359) |
| web-time | 1.1.0 | [MIT](#license-mit) | [N365](#cargo-notice-365), [N366](#cargo-notice-366) |
| weezl | 0.1.12 | [MIT](#license-mit) | [N367](#cargo-notice-367) |
| wgpu | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| wgpu-core | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| wgpu-core-deps-windows-linux-android | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| wgpu-hal | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| wgpu-naga-bridge | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| wgpu-types | 30.0.1 | [MIT](#license-mit) | [N215](#cargo-notice-215) |
| which | 8.0.6 | [MIT](#license-mit) | [N368](#cargo-notice-368) |
| winapi-util | 0.1.11 | [MIT](#license-mit) | [N007](#cargo-notice-007), [N290](#cargo-notice-290) |
| windows | 0.58.0 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows | 0.62.2 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-collections | 0.3.2 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-core | 0.58.0 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-core | 0.62.2 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-future | 0.3.2 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-link | 0.2.1 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-native-keyring-store | 1.1.0 | [MIT](#license-mit) | [N011](#cargo-notice-011) |
| windows-numerics | 0.3.1 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-registry | 0.6.1 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-result | 0.2.0 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-result | 0.4.1 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-strings | 0.1.0 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-strings | 0.5.1 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-sys | 0.61.2 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-targets | 0.52.6 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows-threading | 0.2.1 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| windows_x86_64_msvc | 0.52.6 | [MIT](#license-mit) | [N369](#cargo-notice-369), [N288](#cargo-notice-288) |
| winnow | 0.7.14 | [MIT](#license-mit) | [N370](#cargo-notice-370) |
| winnow | 1.0.4 | [MIT](#license-mit) | [N370](#cargo-notice-370) |
| writeable | 0.6.4 | Unicode-3.0 | [N166](#cargo-notice-166) |
| x11rb | 0.13.2 | [MIT](#license-mit) | [N371](#cargo-notice-371) |
| x11rb-protocol | 0.13.2 | [MIT](#license-mit) | [N371](#cargo-notice-371) |
| xcursor | 0.3.11 | [MIT](#license-mit) | [N372](#cargo-notice-372) |
| xim-ctext | 0.3.0 | [MIT](#license-mit) | [N373](#cargo-notice-373) |
| xim-parser | 0.2.2 | [MIT](#license-mit) | [N373](#cargo-notice-373) |
| xkbcommon | 0.8.0 | [MIT](#license-mit) | [N374](#cargo-notice-374) |
| xkeysym | 0.2.1 | [MIT](#license-mit) | [N375](#cargo-notice-375), [N376](#cargo-notice-376) |
| xml5ever | 0.18.1 | [MIT](#license-mit) | [N152](#cargo-notice-152) |
| xmlwriter | 0.1.0 | [MIT](#license-mit) | [N377](#cargo-notice-377) |
| yazi | 0.2.1 | [MIT](#license-mit) | [N323](#cargo-notice-323) |
| yeslogic-fontconfig-sys | 6.0.1 | [MIT](#license-mit) | [N378](#cargo-notice-378) |
| yoke | 0.8.4 | Unicode-3.0 | [N166](#cargo-notice-166) |
| zbus | 5.19.0 | [MIT](#license-mit) | [N379](#cargo-notice-379) |
| zbus-lockstep | 0.5.2 | [MIT](#license-mit) | [N380](#cargo-notice-380) |
| zbus-secret-service-keyring-store | 1.0.1 | [MIT](#license-mit) | [N011](#cargo-notice-011) |
| zbus_names | 4.3.5 | [MIT](#license-mit) | [N379](#cargo-notice-379) |
| zbus_xml | 5.2.1 | [MIT](#license-mit) | [N379](#cargo-notice-379) |
| zcheapstr | 1.1.0 | [MIT](#license-mit) | [N381](#cargo-notice-381) |
| zed-font-kit | 0.14.1-zed | [MIT](#license-mit) | [N382](#cargo-notice-382) |
| zed-xim | 0.4.0-zed | [MIT](#license-mit) | [N373](#cargo-notice-373) |
| zeno | 0.3.3 | [MIT](#license-mit) | [N323](#cargo-notice-323) |
| zerocopy | 0.8.31 | [MIT](#license-mit) | [N383](#cargo-notice-383), [N384](#cargo-notice-384), [T011](#cargo-license-text-011) |
| zerofrom | 0.1.6 | Unicode-3.0 | [N166](#cargo-notice-166) |
| zeroize | 1.9.2 | [MIT](#license-mit) | [N385](#cargo-notice-385) |
| zerotrie | 0.2.5 | Unicode-3.0 | [N166](#cargo-notice-166) |
| zerovec | 0.11.9 | Unicode-3.0 | [N166](#cargo-notice-166) |
| zip | 9.8.2 | [MIT](#license-mit) | [N313](#cargo-notice-313) |
| zlib-rs | 0.6.8 | Zlib | [N386](#cargo-notice-386), [T004](#cargo-license-text-004) |
| zmij | 1.0.21 | [MIT](#license-mit) | [N010](#cargo-notice-010) |
| zune-core | 0.4.12 | [MIT](#license-mit) | [N387](#cargo-notice-387) |
| zune-core | 0.5.3 | [MIT](#license-mit) | [N388](#cargo-notice-388) |
| zune-inflate | 0.2.54 | [MIT](#license-mit) | [N389](#cargo-notice-389) |
| zune-jpeg | 0.4.21 | [MIT](#license-mit) | [N387](#cargo-notice-387) |
| zune-jpeg | 0.5.15 | [MIT](#license-mit) | [N388](#cargo-notice-388) |
| zvariant | 5.15.1 | [MIT](#license-mit) | [N379](#cargo-notice-379) |
| zvariant_utils | 4.2.0 | [MIT](#license-mit) | [N390](#cargo-notice-390) |

### MPL-2.0 source availability

Компонент `option-ext 0.2.0` предоставлен под MPL-2.0. Опубликованный исходный выпуск доступен по адресу https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate; SHA-256 `04744f49eae99ab78e0d5c0b603ab218f515ea8cfe5a456d7629ad883a3b6e7d`. Полные условия MPL-2.0 сохранены среди его уведомлений ниже. Условия MPL относятся к охватываемым ими файлам компонента.

### Вложенные и платформенные материалы

Отдельные notices сохраняются для ring/AWS-LC и другого нативного кода, protocol definitions Wayland/Plasma, адаптированной документации Apple Security Framework и иных указанных upstream материалов. Такие тексты относятся к соответствующему вложенному материалу и не меняют лицензию всего проекта. Наличие опционального native notice не утверждает включение этого материала в каждый бинарник.

Для сборок с FreeType из предоставленных альтернатив выбрана FreeType License (FTL). This software uses the FreeType project (https://freetype.org). Предоставленный FTL notice: Copyright 1996-2002, 2006 by David Turner, Robert Wilhelm, and Werner Lemberg. Полный текст FTL приведён ниже.

### Предоставленные уведомления и copyright

<a id="cargo-notice-001"></a>
#### N001 — accesskit@0.24.1, accesskit_atspi_common@0.19.1, accesskit_consumer@0.38.0, accesskit_macos@0.26.3, accesskit_unix@0.22.1, accesskit_windows@0.34.0

Источник: https://static.crates.io/crates/accesskit/accesskit-0.24.1.crate, https://static.crates.io/crates/accesskit_atspi_common/accesskit_atspi_common-0.19.1.crate, https://static.crates.io/crates/accesskit_consumer/accesskit_consumer-0.38.0.crate, https://static.crates.io/crates/accesskit_macos/accesskit_macos-0.26.3.crate, https://static.crates.io/crates/accesskit_unix/accesskit_unix-0.22.1.crate, https://static.crates.io/crates/accesskit_windows/accesskit_windows-0.34.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
The AccessKit contributors
```

<a id="cargo-notice-002"></a>
#### N002 — addr2line@0.27.1

Источник: https://static.crates.io/crates/addr2line/addr2line-0.27.1.crate

```text
Copyright (c) 2016-2018 The gimli Developers
```

<a id="cargo-notice-003"></a>
#### N003 — adler2@2.0.1

Источник: https://static.crates.io/crates/adler2/adler2-2.0.1.crate

```text
Copyright (C) Jonas Schievink <jonasschievink@gmail.com>
```

<a id="cargo-notice-004"></a>
#### N004 — aes@0.8.4

Источник: https://static.crates.io/crates/aes/aes-0.8.4.crate

```text
Copyright (c) 2018 Artyom Pavlov
```

<a id="cargo-notice-005"></a>
#### N005 — aes@0.9.3

Источник: https://static.crates.io/crates/aes/aes-0.9.3.crate

```text
Copyright (c) 2018-2024 The RustCrypto Project Developers
Copyright (c) 2018 Artyom Pavlov
```

<a id="cargo-notice-006"></a>
#### N006 — ahash@0.8.12

Источник: https://static.crates.io/crates/ahash/ahash-0.8.12.crate

```text
Copyright (c) 2018 Tom Kaitchuck
```

<a id="cargo-notice-007"></a>
#### N007 — aho-corasick@1.1.4, byteorder@1.5.0, globset@0.4.19, memchr@2.7.6, same-file@1.0.6, walkdir@2.5.0, winapi-util@0.1.11

Источник: https://static.crates.io/crates/aho-corasick/aho-corasick-1.1.4.crate, https://static.crates.io/crates/byteorder/byteorder-1.5.0.crate, https://static.crates.io/crates/globset/globset-0.4.19.crate, https://static.crates.io/crates/memchr/memchr-2.7.6.crate, https://static.crates.io/crates/same-file/same-file-1.0.6.crate, https://static.crates.io/crates/walkdir/walkdir-2.5.0.crate, https://static.crates.io/crates/winapi-util/winapi-util-0.1.11.crate

```text
This project is dual-licensed under the Unlicense and MIT licenses.

You may use this code under the terms of either license.
```

<a id="cargo-notice-008"></a>
#### N008 — aho-corasick@1.1.4, byteorder-lite@0.1.0, byteorder@1.5.0, globset@0.4.19, memchr@2.7.6, walkdir@2.5.0

Источник: https://static.crates.io/crates/aho-corasick/aho-corasick-1.1.4.crate, https://static.crates.io/crates/byteorder-lite/byteorder-lite-0.1.0.crate, https://static.crates.io/crates/byteorder/byteorder-1.5.0.crate, https://static.crates.io/crates/globset/globset-0.4.19.crate, https://static.crates.io/crates/memchr/memchr-2.7.6.crate, https://static.crates.io/crates/walkdir/walkdir-2.5.0.crate

```text
Copyright (c) 2015 Andrew Gallant
```

<a id="cargo-notice-009"></a>
#### N009 — allocator-api2@0.2.21

Источник: https://static.crates.io/crates/allocator-api2/allocator-api2-0.2.21.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Zakarum <zaq.dev@icloud.com>
```

<a id="cargo-notice-010"></a>
#### N010 — anyhow@1.0.105, dyn-clone@1.0.20, inventory@0.3.25, itoa@1.0.15, quote@1.0.47, ref-cast@1.0.27, semver@1.0.23, serde_bytes@0.11.19, syn@3.0.6, thiserror@1.0.69, thiserror@2.0.21, zmij@1.0.21

Источник: https://static.crates.io/crates/anyhow/anyhow-1.0.105.crate, https://static.crates.io/crates/dyn-clone/dyn-clone-1.0.20.crate, https://static.crates.io/crates/inventory/inventory-0.3.25.crate, https://static.crates.io/crates/itoa/itoa-1.0.15.crate, https://static.crates.io/crates/quote/quote-1.0.47.crate, https://static.crates.io/crates/ref-cast/ref-cast-1.0.27.crate, https://static.crates.io/crates/semver/semver-1.0.23.crate, https://static.crates.io/crates/serde_bytes/serde_bytes-0.11.19.crate, https://static.crates.io/crates/syn/syn-3.0.6.crate, https://static.crates.io/crates/thiserror/thiserror-1.0.69.crate, https://static.crates.io/crates/thiserror/thiserror-2.0.21.crate, https://static.crates.io/crates/zmij/zmij-1.0.21.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
David Tolnay <dtolnay@gmail.com>
```

<a id="cargo-notice-011"></a>
#### N011 — apple-native-keyring-store@1.0.2, keyring-core@1.0.1, keyring@4.2.0, windows-native-keyring-store@1.1.0, zbus-secret-service-keyring-store@1.0.1

Источник: https://static.crates.io/crates/apple-native-keyring-store/apple-native-keyring-store-1.0.2.crate, https://static.crates.io/crates/keyring-core/keyring-core-1.0.1.crate, https://static.crates.io/crates/keyring/keyring-4.2.0.crate, https://static.crates.io/crates/windows-native-keyring-store/windows-native-keyring-store-1.1.0.crate, https://static.crates.io/crates/zbus-secret-service-keyring-store/zbus-secret-service-keyring-store-1.0.1.crate

```text
Copyright (c) 2016 keyring Developers
```

<a id="cargo-notice-012"></a>
#### N012 — arc-swap@1.9.3

Источник: https://static.crates.io/crates/arc-swap/arc-swap-1.9.3.crate

```text
Copyright (c) 2017 arc-swap developers
```

<a id="cargo-notice-013"></a>
#### N013 — arrayref@0.3.9

Источник: https://static.crates.io/crates/arrayref/arrayref-0.3.9.crate

```text
Copyright (c) 2015 David Roundy <roundyd@physics.oregonstate.edu>
All rights reserved.
```

<a id="cargo-notice-014"></a>
#### N014 — arrayvec@0.7.6

Источник: https://static.crates.io/crates/arrayvec/arrayvec-0.7.6.crate

```text
Copyright (c) Ulrik Sverdrup "bluss" 2015-2023
```

<a id="cargo-notice-015"></a>
#### N015 — as-raw-xcb-connection@1.0.1

Источник: https://static.crates.io/crates/as-raw-xcb-connection/as-raw-xcb-connection-1.0.1.crate

```text
Copyright 2019 as-raw-xcb-connection Contributers
```

<a id="cargo-notice-016"></a>
#### N016 — ash@0.38.0+1.3.281

Источник: https://static.crates.io/crates/ash/ash-0.38.0%2B1.3.281.crate

```text
Copyright 2016 Maik Klein
```

<a id="cargo-notice-017"></a>
#### N017 — ash@0.38.0+1.3.281

Источник: https://static.crates.io/crates/ash/ash-0.38.0%2B1.3.281.crate

```text
Copyright (c) 2016 ASH
```

<a id="cargo-notice-018"></a>
#### N018 — ashpd@0.13.13

Источник: https://static.crates.io/crates/ashpd/ashpd-0.13.13.crate

```text
Copyright (c) 2020 Bilal Elmoussaoui
```

<a id="cargo-notice-019"></a>
#### N019 — async-broadcast@0.7.2

Источник: https://static.crates.io/crates/async-broadcast/async-broadcast-0.7.2.crate

```text
Copyright 2020 Yoshua Wuyts
```

<a id="cargo-notice-020"></a>
#### N020 — async-broadcast@0.7.2

Источник: https://static.crates.io/crates/async-broadcast/async-broadcast-0.7.2.crate

```text
Copyright (c) 2020 Yoshua Wuyts
```

<a id="cargo-notice-021"></a>
#### N021 — async-channel@2.5.0, async-fs@2.2.0, async-io@2.6.0, async-lock@3.4.2, async-net@2.0.0, async-process@2.5.0, async-task@4.7.1, fastrand@2.5.0, smol@2.0.2, waker-fn@1.2.0

Источник: https://static.crates.io/crates/async-channel/async-channel-2.5.0.crate, https://static.crates.io/crates/async-fs/async-fs-2.2.0.crate, https://static.crates.io/crates/async-io/async-io-2.6.0.crate, https://static.crates.io/crates/async-lock/async-lock-3.4.2.crate, https://static.crates.io/crates/async-net/async-net-2.0.0.crate, https://static.crates.io/crates/async-process/async-process-2.5.0.crate, https://static.crates.io/crates/async-task/async-task-4.7.1.crate, https://static.crates.io/crates/fastrand/fastrand-2.5.0.crate, https://static.crates.io/crates/smol/smol-2.0.2.crate, https://static.crates.io/crates/waker-fn/waker-fn-1.2.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Stjepan Glavina <stjepang@gmail.com>
```

<a id="cargo-notice-022"></a>
#### N022 — async-executor@1.14.0, event-listener@5.4.1, piper@0.2.5, polling@3.11.0

Источник: https://static.crates.io/crates/async-executor/async-executor-1.14.0.crate, https://static.crates.io/crates/event-listener/event-listener-5.4.1.crate, https://static.crates.io/crates/piper/piper-0.2.5.crate, https://static.crates.io/crates/polling/polling-3.11.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Stjepan Glavina <stjepang@gmail.com>
John Nunley <dev@notgull.net>
```

<a id="cargo-notice-023"></a>
#### N023 — async-signal@0.2.14, event-listener-strategy@0.5.4

Источник: https://static.crates.io/crates/async-signal/async-signal-0.2.14.crate, https://static.crates.io/crates/event-listener-strategy/event-listener-strategy-0.5.4.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
John Nunley <dev@notgull.net>
```

<a id="cargo-notice-024"></a>
#### N024 — atoi@2.0.0

Источник: https://static.crates.io/crates/atoi/atoi-2.0.0.crate

```text
Copyright (c) 2017
```

<a id="cargo-notice-025"></a>
#### N025 — atomic-waker@1.1.2, futures-lite@2.6.1

Источник: https://static.crates.io/crates/atomic-waker/atomic-waker-1.1.2.crate, https://static.crates.io/crates/futures-lite/futures-lite-2.6.1.crate

```text
===============================================================================

Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

===============================================================================

Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors
```

<a id="cargo-notice-026"></a>
#### N026 — atspi-common@0.13.0, atspi-proxies@0.13.0, atspi@0.29.0

Источник: https://static.crates.io/crates/atspi-common/atspi-common-0.13.0.crate, https://static.crates.io/crates/atspi-proxies/atspi-proxies-0.13.0.crate, https://static.crates.io/crates/atspi/atspi-0.29.0.crate

```text
Copyright (c) 2022 Tait Hoyem <tait@tait.tech>
```

<a id="cargo-notice-027"></a>
#### N027 — aws-lc-rs@1.16.3

Источник: https://static.crates.io/crates/aws-lc-rs/aws-lc-rs-1.16.3.crate

```text
SPDX-License-Identifier: ISC AND (Apache-2.0 OR ISC)


Apache 2.0 license
-------------------------------------


                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.


ISC license
-------------------------------------


Copyright Amazon.com, Inc. or its affiliates.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

<a id="cargo-notice-028"></a>
#### N028 — aws-lc-sys@0.40.0

Источник: https://static.crates.io/crates/aws-lc-sys/aws-lc-sys-0.40.0.crate

````text
AWS Libcrypto (AWS-LC)

AWS-LC is a fork of BoringSSL, which is itself a fork of OpenSSL.
Content from these and other sources retains their original licensing,
as described below. New files from AWS-LC are made available under the Apache-2.0 license OR the ISC
license. These licenses are reproduced at the bottom of this file.

```
Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
SPDX-License-Identifier: Apache-2.0 OR ISC
```


================================================================================
BoringSSL
================================================================================

BoringSSL is a Google-maintained fork of OpenSSL. Historically, code
authored by Google for BoringSSL was licensed under the ISC License.
BoringSSL has since relicensed upstream to Apache License 2.0. Existing
AWS-LC code originating from BoringSSL retains its ISC license, while
newer code taken from BoringSSL is licensed under Apache License 2.0.

```
Copyright (c) 2014-2024 Google Inc.
SPDX-License-Identifier: ISC
```

Additional individual contributions to BoringSSL-derived code are
covered under the ISC license:

  - Brian Smith (Copyright 2016)
  - Robert Nagy (Copyright 2022)
  - Arm Ltd (Copyright 2020)

```
Copyright (c) 2025-2026 Google Inc.
SPDX-License-Identifier: Apache-2.0
```

================================================================================
OpenSSL
================================================================================

Code derived from the OpenSSL project is licensed under the
Apache License, Version 2.0.

```
Copyright (c) 1998-2011 The OpenSSL Project. All rights reserved.
SPDX-License-Identifier: Apache-2.0
```

Some OpenSSL-derived files also carry the original SSLeay copyright:

```
Copyright (c) 1995-1998 Eric Young (eay@cryptsoft.com). All rights reserved.
SPDX-License-Identifier: Apache-2.0
```

Portions of OpenSSL-derived code include contributions from:

  - Sun Microsystems, Inc. (Copyright 2002)
  - Nokia (Copyright 2005)
  - Intel Corporation (Copyright 2012-2021)

These contributions are covered under the Apache-2.0 license.

================================================================================
mlkem-native
================================================================================

Code from the mlkem-native project is licensed under Apache License 2.0 or MIT or ISC.

```
Copyright (c) The mlkem-native project authors.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
mldsa-native
================================================================================

Code from the mldsa-native project is licensed under Apache License 2.0 or MIT or ISC

```
Copyright (c) The mldsa-native project authors.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
Third-Party Libraries (compiled into libcrypto/libssl)
================================================================================

Fiat Cryptography
-----------------
Synthesizing Correct-by-Construction Code for Cryptographic Primitives.
See third_party/fiat/LICENSE.

```
Copyright (c) 2015-2020 the fiat-crypto authors.
SPDX-License-Identifier: MIT
```

s2n-bignum
----------
Integer arithmetic routines for cryptography.
See third_party/s2n-bignum/s2n-bignum-imported/LICENSE.

```
Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0
```

Note: ML-KEM/SHA3 code within s2n-bignum is licensed as
Apache-2.0 OR ISC OR MIT (with attribution), sourced from the
mlkem-native project.

Jitter Entropy RNG
-------------------
CPU Jitter Random Number Generator Library.
See third_party/jitterentropy/jitterentropy-library/LICENSE.

The Jitter Entropy library is dual-licensed under a BSD-style license
and the GNU General Public License Version 2. Amazon expressly elects
to distribute the package under the 3-Clause BSD License and NOT under
GNU General Public License Version 2.

```
Copyright (C) 2017 - 2025, Stephan Mueller <smueller@chronox.de>.
SPDX-License-Identifier: BSD-3-Clause
```

Keccak / AES Reference Implementations
---------------------------------------
Public domain (CC0) contributions.
https://creativecommons.org/public-domain/cc0

Code from sources and by authors listed in comments on top of the respective files.


================================================================================
Third-Party Libraries (NOT compiled into libcrypto/libssl)
================================================================================

The following are used for testing and build tooling only. Distributing
code linked against AWS-LC (libcrypto/libssl) does NOT trigger these
license obligations.

Google Test
-----------
See third_party/googletest/LICENSE.

```
Copyright 2008 Google Inc.
SPDX-License-Identifier: BSD-3-Clause
```

Go Standard Library
-------------------
Code in ssl/test/runner/ is derived from the Go standard library.

```
Copyright (c) The Go Authors. All rights reserved.
SPDX-License-Identifier: BSD-3-Clause
```

Wycheproof Test Vectors
------------------------
Project Wycheproof is a community managed repository of test vectors that can be used by cryptography library
developers to test against known attacks, specification inconsistencies, and other various implementation bugs.

See third_party/wycheproof_testvectors/LICENSE.

```
SPDX-License-Identifier: Apache-2.0
```


================================================================================
Full License Texts
================================================================================

Apache License 2.0
------------------
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

APPENDIX: How to apply the Apache License to your work.

To apply the Apache License to your work, attach the following boilerplate notice, with the fields enclosed by brackets "[]" replaced with your own identifying information. (Don't include the brackets!) The text should be enclosed in the appropriate comment syntax for the file format. We also recommend that a file or class name and description of purpose be included on the same "printed page" as the copyright notice for easier identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

ISC License
-----------
Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.

MIT License
-----------
The full standard MIT terms are reproduced in section "license-mit" of this document.

BSD 3-Clause License
--------------------
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived
   from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

MIT No Attribution (MIT-0)
--------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

<a id="cargo-notice-029"></a>
#### N029 — aws-lc-sys@0.40.0

Источник: https://static.crates.io/crates/aws-lc-sys/aws-lc-sys-0.40.0.crate

```text
Copyright (c) 2015-2020 the fiat-crypto authors (see
https://github.com/mit-plv/fiat-crypto/blob/master/AUTHORS).
```

<a id="cargo-notice-030"></a>
#### N030 — axum@0.8.9

Источник: https://static.crates.io/crates/axum/axum-0.8.9.crate

```text
Copyright (c) 2019 axum Contributors
```

<a id="cargo-notice-031"></a>
#### N031 — axum-core@0.5.5

Источник: https://static.crates.io/crates/axum-core/axum-core-0.5.5.crate

```text
Copyright 2021 axum Contributors
```

<a id="cargo-notice-032"></a>
#### N032 — backon@1.6.0

Источник: https://static.crates.io/crates/backon/backon-1.6.0.crate

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2021 Datafuse Labs

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

<a id="cargo-notice-033"></a>
#### N033 — backtrace@0.3.77, cfg-if@1.0.4, openssl-probe@0.1.6, openssl-probe@0.2.1, openssl-sys@0.9.111, rustc-demangle@0.1.28, scoped-tls@1.0.1, socket2@0.6.3

Источник: https://static.crates.io/crates/backtrace/backtrace-0.3.77.crate, https://static.crates.io/crates/cfg-if/cfg-if-1.0.4.crate, https://static.crates.io/crates/openssl-probe/openssl-probe-0.1.6.crate, https://static.crates.io/crates/openssl-probe/openssl-probe-0.2.1.crate, https://static.crates.io/crates/openssl-sys/openssl-sys-0.9.111.crate, https://static.crates.io/crates/rustc-demangle/rustc-demangle-0.1.28.crate, https://static.crates.io/crates/scoped-tls/scoped-tls-1.0.1.crate, https://static.crates.io/crates/socket2/socket2-0.6.3.crate

```text
Copyright (c) 2014 Alex Crichton
```

<a id="cargo-notice-034"></a>
#### N034 — base62@2.2.6

Источник: https://static.crates.io/crates/base62/base62-2.2.6.crate

```text
Copyright (c) 2015 François Bernier
```

<a id="cargo-notice-035"></a>
#### N035 — base64@0.22.1

Источник: https://static.crates.io/crates/base64/base64-0.22.1.crate

```text
Copyright (c) 2015 Alice Maz
```

<a id="cargo-notice-036"></a>
#### N036 — base64@0.23.1

Источник: https://static.crates.io/crates/base64/base64-0.23.1.crate

```text
Copyright (c) 2025 Alice Maz, Marshall Pierce
```

<a id="cargo-notice-037"></a>
#### N037 — bit-set@0.10.0

Источник: https://static.crates.io/crates/bit-set/bit-set-0.10.0.crate

```text
Copyright (c) 2026 The Rust Project Developers
```

<a id="cargo-notice-038"></a>
#### N038 — bit-vec@0.9.1

Источник: https://static.crates.io/crates/bit-vec/bit-vec-0.9.1.crate

```text
Copyright (c) 2023 The Rust Project Developers
```

<a id="cargo-notice-039"></a>
#### N039 — bit_field@0.10.3

Источник: https://static.crates.io/crates/bit_field/bit_field-0.10.3.crate

```text
Copyright (c) 2016 Philipp Oppermann
```

<a id="cargo-notice-040"></a>
#### N040 — bitflags@1.3.2, bitflags@2.13.2, log@0.4.34, num-bigint-dig@0.9.1, num-bigint@0.4.8, num-complex@0.4.6, num-integer@0.1.47, num-iter@0.1.46, num-rational@0.4.2, num-traits@0.2.19, num@0.4.3, regex-automata@0.4.13, regex-syntax@0.8.8, regex@1.12.2

Источник: https://static.crates.io/crates/bitflags/bitflags-1.3.2.crate, https://static.crates.io/crates/bitflags/bitflags-2.13.2.crate, https://static.crates.io/crates/log/log-0.4.34.crate, https://static.crates.io/crates/num-bigint-dig/num-bigint-dig-0.9.1.crate, https://static.crates.io/crates/num-bigint/num-bigint-0.4.8.crate, https://static.crates.io/crates/num-complex/num-complex-0.4.6.crate, https://static.crates.io/crates/num-integer/num-integer-0.1.47.crate, https://static.crates.io/crates/num-iter/num-iter-0.1.46.crate, https://static.crates.io/crates/num-rational/num-rational-0.4.2.crate, https://static.crates.io/crates/num-traits/num-traits-0.2.19.crate, https://static.crates.io/crates/num/num-0.4.3.crate, https://static.crates.io/crates/regex-automata/regex-automata-0.4.13.crate, https://static.crates.io/crates/regex-syntax/regex-syntax-0.8.8.crate, https://static.crates.io/crates/regex/regex-1.12.2.crate

```text
Copyright (c) 2014 The Rust Project Developers
```

<a id="cargo-notice-041"></a>
#### N041 — block-buffer@0.10.4, block-padding@0.3.3

Источник: https://static.crates.io/crates/block-buffer/block-buffer-0.10.4.crate, https://static.crates.io/crates/block-padding/block-padding-0.3.3.crate

```text
Copyright (c) 2018-2019 The RustCrypto Project Developers
```

<a id="cargo-notice-042"></a>
#### N042 — block-buffer@0.12.1, block-padding@0.4.2

Источник: https://static.crates.io/crates/block-buffer/block-buffer-0.12.1.crate, https://static.crates.io/crates/block-padding/block-padding-0.4.2.crate

```text
Copyright (c) 2018-2025 The RustCrypto Project Developers
```

<a id="cargo-notice-043"></a>
#### N043 — block2@0.6.2, dispatch2@0.3.1, objc2-app-kit@0.3.2, objc2-cloud-kit@0.3.2, objc2-core-data@0.3.2, objc2-core-foundation@0.3.2, objc2-core-graphics@0.3.2, objc2-core-image@0.3.2, objc2-core-services@0.3.2, objc2-core-text@0.3.2, objc2-core-video@0.3.2, objc2-encode@4.1.0, objc2-foundation@0.3.2, objc2-metal@0.3.2, objc2-quartz-core@0.3.2, objc2-security@0.3.2, objc2-uniform-type-identifiers@0.3.2, objc2-user-notifications@0.3.2, objc2@0.6.4

Источник: https://github.com/madsmtm/objc2/blob/7b1abfd750a2cacaea71d6a56ecfb83cb7de560b/LICENSE.md, https://raw.githubusercontent.com/madsmtm/objc2/7b1abfd750a2cacaea71d6a56ecfb83cb7de560b/LICENSE.md, https://raw.githubusercontent.com/madsmtm/objc2/8852b424193ca41602281b3d7540d7c8ed51e49a/LICENSE.md, https://raw.githubusercontent.com/madsmtm/objc2/8d214f5477365ffcbcbb7de058c86ed9a518efb7/LICENSE.md, https://raw.githubusercontent.com/madsmtm/objc2/b4167b582b2f75f9a1be75495c41b765344fd03c/LICENSE.md

```text
# License

The licensing of these crates is a bit complicated:
- The crates `objc2`, `block2`, `objc2-foundation` and `objc2-encode` are
  [currently][#23] licensed under [the MIT license][MIT].
- All other crates are trio-licensed under the [Zlib], [Apache-2.0] or [MIT]
  license, at your option.

Furthermore, the crates are (usually automatically) derived from Apple SDKs,
and that may have implications for licensing, see below for details.

[#23]: https://github.com/madsmtm/objc2/issues/23
[MIT]: https://opensource.org/license/MIT
[Zlib]: https://zlib.net/zlib_license.html
[Apache-2.0]: https://www.apache.org/licenses/LICENSE-2.0


## Apple SDKs

These crates are derived from Apple SDKs shipped with Xcode. You can obtain a
copy of the Xcode license at:

https://www.apple.com/legal/sla/docs/xcode.pdf

Or by typing `xcodebuild -license` in your terminal.

From reading the license, it is unclear whether distributing derived works
such as these crates are allowed?

But in any case, to practically use these crates, you will have to link, and
that only works when you have the correct Xcode SDK available to provide the
required `.tbd` files, which is why we choose to still use the normal SPDX
identifiers in the crates (Xcode is required to use the crates, and when using
Xcode you have already agreed to the Xcode license).
```

<a id="cargo-notice-044"></a>
#### N044 — blocking@1.7.0, pin-project-lite@0.2.16, pin-project@1.1.13

Источник: https://static.crates.io/crates/blocking/blocking-1.7.0.crate, https://static.crates.io/crates/pin-project-lite/pin-project-lite-0.2.16.crate, https://static.crates.io/crates/pin-project/pin-project-1.1.13.crate

```text
The published Cargo.toml declares Apache-2.0 OR MIT. A separately named author/copyright notice was not supplied in the inspected package metadata and legal files.
```

<a id="cargo-notice-045"></a>
#### N045 — bstr@1.13.1

Источник: https://static.crates.io/crates/bstr/bstr-1.13.1.crate

```text
This project is licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
   https://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   https://opensource.org/licenses/MIT)

at your option.
```

<a id="cargo-notice-046"></a>
#### N046 — bstr@1.13.1

Источник: https://static.crates.io/crates/bstr/bstr-1.13.1.crate

```text
Copyright (c) 2018-2019 Andrew Gallant
```

<a id="cargo-notice-047"></a>
#### N047 — bytemuck@1.25.2

Источник: https://static.crates.io/crates/bytemuck/bytemuck-1.25.2.crate

```text
MIT License

Copyright (c) 2019 Daniel "Lokathor" Gee.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next paragraph) shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-048"></a>
#### N048 — bytemuck@1.25.2, tinyvec@1.10.0

Источник: https://static.crates.io/crates/bytemuck/bytemuck-1.25.2.crate, https://static.crates.io/crates/tinyvec/tinyvec-1.10.0.crate

```text
Copyright (c) 2019 Daniel "Lokathor" Gee.
```

<a id="cargo-notice-049"></a>
#### N049 — bytes@1.11.0

Источник: https://static.crates.io/crates/bytes/bytes-1.11.0.crate

```text
Copyright (c) 2018 Carl Lerche
```

<a id="cargo-notice-050"></a>
#### N050 — calloop@0.14.5

Источник: https://static.crates.io/crates/calloop/calloop-0.14.5.crate

```text
Copyright (c) 2018 Victor Berger
```

<a id="cargo-notice-051"></a>
#### N051 — calloop-wayland-source@0.4.1

Источник: https://static.crates.io/crates/calloop-wayland-source/calloop-wayland-source-0.4.1.crate

```text
Copyright (c) 2023 Kirill Chibisov
```

<a id="cargo-notice-052"></a>
#### N052 — cbc@0.1.2, cbc@0.2.1

Источник: https://static.crates.io/crates/cbc/cbc-0.1.2.crate, https://static.crates.io/crates/cbc/cbc-0.2.1.crate

```text
Copyright (c) 2018-2022 RustCrypto Developers
Copyright (c) 2018 Artyom Pavlov
```

<a id="cargo-notice-053"></a>
#### N053 — chacha20@0.10.0

Источник: https://static.crates.io/crates/chacha20/chacha20-0.10.0.crate

```text
Copyright (c) 2019-2026 The RustCrypto Project Developers
```

<a id="cargo-notice-054"></a>
#### N054 — chrono@0.4.45

Источник: https://static.crates.io/crates/chrono/chrono-0.4.45.crate

```text
Rust-chrono is dual-licensed under The MIT License [1] and
Apache 2.0 License [2]. Copyright (c) 2014--2026, Kang Seonghoon and
contributors.

Nota Bene: This is same as the Rust Project's own license.


[1]: <http://opensource.org/licenses/MIT>, which is reproduced below:

~~~~
The MIT License (MIT)

Copyright (c) 2014, Kang Seonghoon.

The full standard MIT terms are reproduced in section "license-mit" of this document.
~~~~


[2]: <http://www.apache.org/licenses/LICENSE-2.0>, which is reproduced below:

~~~~
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~
```

<a id="cargo-notice-055"></a>
#### N055 — cipher@0.4.4

Источник: https://static.crates.io/crates/cipher/cipher-0.4.4.crate

```text
Copyright (c) 2016-2020 RustCrypto Developers
```

<a id="cargo-notice-056"></a>
#### N056 — cipher@0.5.2

Источник: https://static.crates.io/crates/cipher/cipher-0.5.2.crate

```text
Copyright (c) 2016-2025 RustCrypto Developers
```

<a id="cargo-notice-057"></a>
#### N057 — cmov@0.5.4, hybrid-array@0.4.10

Источник: https://static.crates.io/crates/cmov/cmov-0.5.4.crate, https://static.crates.io/crates/hybrid-array/hybrid-array-0.4.10.crate

```text
Copyright (c) 2022-2026 The RustCrypto Project Developers
```

<a id="cargo-notice-058"></a>
#### N058 — codespan-reporting@0.13.1, gethostname@1.1.0, prost-types@0.14.6, prost@0.14.6, ring@0.17.14, self_cell@1.3.0, similar@2.7.0, spirv@0.4.0+sdk-1.4.341.0, unicode-linebreak@0.1.5

Источник: https://raw.githubusercontent.com/gfx-rs/rspirv/8afc3d0ac8e158128cd1410bb2e4b4c26ab11bb4/LICENSE, https://static.crates.io/crates/codespan-reporting/codespan-reporting-0.13.1.crate, https://static.crates.io/crates/gethostname/gethostname-1.1.0.crate, https://static.crates.io/crates/prost-types/prost-types-0.14.6.crate, https://static.crates.io/crates/prost/prost-0.14.6.crate, https://static.crates.io/crates/ring/ring-0.17.14.crate, https://static.crates.io/crates/self_cell/self_cell-1.3.0.crate, https://static.crates.io/crates/similar/similar-2.7.0.crate, https://static.crates.io/crates/unicode-linebreak/unicode-linebreak-0.1.5.crate

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

<a id="cargo-notice-059"></a>
#### N059 — color_quant@1.1.0

Источник: https://static.crates.io/crates/color_quant/color_quant-1.1.0.crate

```text
Copyright (c) 2016 PistonDevelopers
```

<a id="cargo-notice-060"></a>
#### N060 — concurrent-queue@2.5.0

Источник: https://static.crates.io/crates/concurrent-queue/concurrent-queue-2.5.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Stjepan Glavina <stjepang@gmail.com>
Taiki Endo <te316e89@gmail.com>
John Nunley <dev@notgull.net>
```

<a id="cargo-notice-061"></a>
#### N061 — const-oid@0.10.2

Источник: https://static.crates.io/crates/const-oid/const-oid-0.10.2.crate

```text
Copyright (c) 2020-2026 The RustCrypto Project Developers
```

<a id="cargo-notice-062"></a>
#### N062 — const-random@0.1.18, hashbrown@0.14.5, hashbrown@0.16.1, hashbrown@0.17.1

Источник: https://static.crates.io/crates/const-random/const-random-0.1.18.crate, https://static.crates.io/crates/hashbrown/hashbrown-0.14.5.crate, https://static.crates.io/crates/hashbrown/hashbrown-0.16.1.crate, https://static.crates.io/crates/hashbrown/hashbrown-0.17.1.crate

```text
Copyright (c) 2016 Amanieu d'Antras
```

<a id="cargo-notice-063"></a>
#### N063 — constant_time_eq@0.6.1, ryu@1.0.20, sync_wrapper@1.0.2

Источник: https://static.crates.io/crates/constant_time_eq/constant_time_eq-0.6.1.crate, https://static.crates.io/crates/ryu/ryu-1.0.20.crate, https://static.crates.io/crates/sync_wrapper/sync_wrapper-1.0.2.crate

```text
Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.
```

<a id="cargo-notice-064"></a>
#### N064 — constant_time_eq@0.6.1, dunce@1.0.5, wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/constant_time_eq/constant_time_eq-0.6.1.crate, https://static.crates.io/crates/dunce/dunce-1.0.5.crate, https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
Creative Commons Legal Code

CC0 1.0 Universal

    CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE
    LEGAL SERVICES. DISTRIBUTION OF THIS DOCUMENT DOES NOT CREATE AN
    ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS
    INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES
    REGARDING THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS
    PROVIDED HEREUNDER, AND DISCLAIMS LIABILITY FOR DAMAGES RESULTING FROM
    THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED
    HEREUNDER.

Statement of Purpose

The laws of most jurisdictions throughout the world automatically confer
exclusive Copyright and Related Rights (defined below) upon the creator
and subsequent owner(s) (each and all, an "owner") of an original work of
authorship and/or a database (each, a "Work").

Certain owners wish to permanently relinquish those rights to a Work for
the purpose of contributing to a commons of creative, cultural and
scientific works ("Commons") that the public can reliably and without fear
of later claims of infringement build upon, modify, incorporate in other
works, reuse and redistribute as freely as possible in any form whatsoever
and for any purposes, including without limitation commercial purposes.
These owners may contribute to the Commons to promote the ideal of a free
culture and the further production of creative, cultural and scientific
works, or to gain reputation or greater distribution for their Work in
part through the use and efforts of others.

For these and/or other purposes and motivations, and without any
expectation of additional consideration or compensation, the person
associating CC0 with a Work (the "Affirmer"), to the extent that he or she
is an owner of Copyright and Related Rights in the Work, voluntarily
elects to apply CC0 to the Work and publicly distribute the Work under its
terms, with knowledge of his or her Copyright and Related Rights in the
Work and the meaning and intended legal effect of CC0 on those rights.

1. Copyright and Related Rights. A Work made available under CC0 may be
protected by copyright and related or neighboring rights ("Copyright and
Related Rights"). Copyright and Related Rights include, but are not
limited to, the following:

  i. the right to reproduce, adapt, distribute, perform, display,
     communicate, and translate a Work;
 ii. moral rights retained by the original author(s) and/or performer(s);
iii. publicity and privacy rights pertaining to a person's image or
     likeness depicted in a Work;
 iv. rights protecting against unfair competition in regards to a Work,
     subject to the limitations in paragraph 4(a), below;
  v. rights protecting the extraction, dissemination, use and reuse of data
     in a Work;
 vi. database rights (such as those arising under Directive 96/9/EC of the
     European Parliament and of the Council of 11 March 1996 on the legal
     protection of databases, and under any national implementation
     thereof, including any amended or successor version of such
     directive); and
vii. other similar, equivalent or corresponding rights throughout the
     world based on applicable law or treaty, and any national
     implementations thereof.

2. Waiver. To the greatest extent permitted by, but not in contravention
of, applicable law, Affirmer hereby overtly, fully, permanently,
irrevocably and unconditionally waives, abandons, and surrenders all of
Affirmer's Copyright and Related Rights and associated claims and causes
of action, whether now known or unknown (including existing as well as
future claims and causes of action), in the Work (i) in all territories
worldwide, (ii) for the maximum duration provided by applicable law or
treaty (including future time extensions), (iii) in any current or future
medium and for any number of copies, and (iv) for any purpose whatsoever,
including without limitation commercial, advertising or promotional
purposes (the "Waiver"). Affirmer makes the Waiver for the benefit of each
member of the public at large and to the detriment of Affirmer's heirs and
successors, fully intending that such Waiver shall not be subject to
revocation, rescission, cancellation, termination, or any other legal or
equitable action to disrupt the quiet enjoyment of the Work by the public
as contemplated by Affirmer's express Statement of Purpose.

3. Public License Fallback. Should any part of the Waiver for any reason
be judged legally invalid or ineffective under applicable law, then the
Waiver shall be preserved to the maximum extent permitted taking into
account Affirmer's express Statement of Purpose. In addition, to the
extent the Waiver is so judged Affirmer hereby grants to each affected
person a royalty-free, non transferable, non sublicensable, non exclusive,
irrevocable and unconditional license to exercise Affirmer's Copyright and
Related Rights in the Work (i) in all territories worldwide, (ii) for the
maximum duration provided by applicable law or treaty (including future
time extensions), (iii) in any current or future medium and for any number
of copies, and (iv) for any purpose whatsoever, including without
limitation commercial, advertising or promotional purposes (the
"License"). The License shall be deemed effective as of the date CC0 was
applied by Affirmer to the Work. Should any part of the License for any
reason be judged legally invalid or ineffective under applicable law, such
partial invalidity or ineffectiveness shall not invalidate the remainder
of the License, and in such case Affirmer hereby affirms that he or she
will not (i) exercise any of his or her remaining Copyright and Related
Rights in the Work or (ii) assert any associated claims and causes of
action with respect to the Work, in either case contrary to Affirmer's
express Statement of Purpose.

4. Limitations and Disclaimers.

 a. No trademark or patent rights held by Affirmer are waived, abandoned,
    surrendered, licensed or otherwise affected by this document.
 b. Affirmer offers the Work as-is and makes no representations or
    warranties of any kind concerning the Work, express, implied,
    statutory or otherwise, including without limitation warranties of
    title, merchantability, fitness for a particular purpose, non
    infringement, or the absence of latent or other defects, accuracy, or
    the present or absence of errors, whether or not discoverable, all to
    the greatest extent permissible under applicable law.
 c. Affirmer disclaims responsibility for clearing rights of other persons
    that may apply to the Work or any use thereof, including without
    limitation any person's Copyright and Related Rights in the Work.
    Further, Affirmer disclaims responsibility for obtaining any necessary
    consents, permissions or other rights required for any use of the
    Work.
 d. Affirmer understands and acknowledges that Creative Commons is not a
    party to this document and has no duty or obligation with respect to
    this CC0 or use of the Work.
```

<a id="cargo-notice-065"></a>
#### N065 — constant_time_eq@0.6.1

Источник: https://static.crates.io/crates/constant_time_eq/constant_time_eq-0.6.1.crate

```text
Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-066"></a>
#### N066 — core-foundation-sys@0.8.7, core-foundation@0.10.1, core-foundation@0.9.4, core-graphics-types@0.2.0, core-graphics@0.24.0, core-text@21.0.0, euclid@0.22.14, string_cache@0.8.9

Источник: https://static.crates.io/crates/core-foundation-sys/core-foundation-sys-0.8.7.crate, https://static.crates.io/crates/core-foundation/core-foundation-0.10.1.crate, https://static.crates.io/crates/core-foundation/core-foundation-0.9.4.crate, https://static.crates.io/crates/core-graphics-types/core-graphics-types-0.2.0.crate, https://static.crates.io/crates/core-graphics/core-graphics-0.24.0.crate, https://static.crates.io/crates/core-text/core-text-21.0.0.crate, https://static.crates.io/crates/euclid/euclid-0.22.14.crate, https://static.crates.io/crates/string_cache/string_cache-0.8.9.crate

```text
Copyright (c) 2012-2013 Mozilla Foundation
```

<a id="cargo-notice-067"></a>
#### N067 — core-graphics@0.24.0, core-text@21.0.0, euclid@0.22.14, unicode-id@0.3.7, unicode-properties@0.1.4, unicode-segmentation@1.13.3, unicode-width@0.2.2

Источник: https://static.crates.io/crates/core-graphics/core-graphics-0.24.0.crate, https://static.crates.io/crates/core-text/core-text-21.0.0.crate, https://static.crates.io/crates/euclid/euclid-0.22.14.crate, https://static.crates.io/crates/unicode-id/unicode-id-0.3.7.crate, https://static.crates.io/crates/unicode-properties/unicode-properties-0.1.4.crate, https://static.crates.io/crates/unicode-segmentation/unicode-segmentation-1.13.3.crate, https://static.crates.io/crates/unicode-width/unicode-width-0.2.2.crate

```text
Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
```

<a id="cargo-notice-068"></a>
#### N068 — core_maths@0.1.1

Источник: https://static.crates.io/crates/core_maths/core_maths-0.1.1.crate

```text
Copyright (c) 2024 Robert Bastian
```

<a id="cargo-notice-069"></a>
#### N069 — cosmic-text@0.19.0

Источник: https://static.crates.io/crates/cosmic-text/cosmic-text-0.19.0.crate

```text
Copyright (c) 2022 System76
```

<a id="cargo-notice-070"></a>
#### N070 — cpubits@0.1.1

Источник: https://static.crates.io/crates/cpubits/cpubits-0.1.1.crate

```text
Copyright (c) 2023-2026 The RustCrypto Project Developers
```

<a id="cargo-notice-071"></a>
#### N071 — cpufeatures@0.2.17, cpufeatures@0.3.0

Источник: https://static.crates.io/crates/cpufeatures/cpufeatures-0.2.17.crate, https://static.crates.io/crates/cpufeatures/cpufeatures-0.3.0.crate

```text
Copyright (c) 2020-2025 The RustCrypto Project Developers
```

<a id="cargo-notice-072"></a>
#### N072 — crc@3.4.0

Источник: https://static.crates.io/crates/crc/crc-3.4.0.crate

```text
Copyright (c) 2017 crc-rs Developers
```

<a id="cargo-notice-073"></a>
#### N073 — crc-catalog@2.4.0

Источник: https://static.crates.io/crates/crc-catalog/crc-catalog-2.4.0.crate

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2019 Akhil Velagapudi

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

<a id="cargo-notice-074"></a>
#### N074 — crc-catalog@2.4.0

Источник: https://static.crates.io/crates/crc-catalog/crc-catalog-2.4.0.crate

```text
Copyright (c) 2019 Akhil Velagapudi
```

<a id="cargo-notice-075"></a>
#### N075 — crc32fast@1.5.2

Источник: https://static.crates.io/crates/crc32fast/crc32fast-1.5.2.crate

```text
Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors
```

<a id="cargo-notice-076"></a>
#### N076 — cron@0.17.0

Источник: https://static.crates.io/crates/cron/cron-0.17.0.crate

```text
Copyright (c) 2015 Zack Slayton
```

<a id="cargo-notice-077"></a>
#### N077 — crossbeam-channel@0.5.17, crossbeam-deque@0.8.8, crossbeam-epoch@0.9.21, crossbeam-queue@0.3.12, crossbeam-utils@0.8.21

Источник: https://static.crates.io/crates/crossbeam-channel/crossbeam-channel-0.5.17.crate, https://static.crates.io/crates/crossbeam-deque/crossbeam-deque-0.8.8.crate, https://static.crates.io/crates/crossbeam-epoch/crossbeam-epoch-0.9.21.crate, https://static.crates.io/crates/crossbeam-queue/crossbeam-queue-0.3.12.crate, https://static.crates.io/crates/crossbeam-utils/crossbeam-utils-0.8.21.crate

```text
Copyright (c) 2019 The Crossbeam Project Developers
```

<a id="cargo-notice-078"></a>
#### N078 — crossbeam-channel@0.5.17

Источник: https://static.crates.io/crates/crossbeam-channel/crossbeam-channel-0.5.17.crate

```text
===============================================================================

matching.go
https://creativecommons.org/licenses/by/3.0/legalcode

Creative Commons Legal Code

Attribution 3.0 Unported

    CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE
    LEGAL SERVICES. DISTRIBUTION OF THIS LICENSE DOES NOT CREATE AN
    ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS
    INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES
    REGARDING THE INFORMATION PROVIDED, AND DISCLAIMS LIABILITY FOR
    DAMAGES RESULTING FROM ITS USE.

License

THE WORK (AS DEFINED BELOW) IS PROVIDED UNDER THE TERMS OF THIS CREATIVE
COMMONS PUBLIC LICENSE ("CCPL" OR "LICENSE"). THE WORK IS PROTECTED BY
COPYRIGHT AND/OR OTHER APPLICABLE LAW. ANY USE OF THE WORK OTHER THAN AS
AUTHORIZED UNDER THIS LICENSE OR COPYRIGHT LAW IS PROHIBITED.

BY EXERCISING ANY RIGHTS TO THE WORK PROVIDED HERE, YOU ACCEPT AND AGREE
TO BE BOUND BY THE TERMS OF THIS LICENSE. TO THE EXTENT THIS LICENSE MAY
BE CONSIDERED TO BE A CONTRACT, THE LICENSOR GRANTS YOU THE RIGHTS
CONTAINED HERE IN CONSIDERATION OF YOUR ACCEPTANCE OF SUCH TERMS AND
CONDITIONS.

1. Definitions

 a. "Adaptation" means a work based upon the Work, or upon the Work and
    other pre-existing works, such as a translation, adaptation,
    derivative work, arrangement of music or other alterations of a
    literary or artistic work, or phonogram or performance and includes
    cinematographic adaptations or any other form in which the Work may be
    recast, transformed, or adapted including in any form recognizably
    derived from the original, except that a work that constitutes a
    Collection will not be considered an Adaptation for the purpose of
    this License. For the avoidance of doubt, where the Work is a musical
    work, performance or phonogram, the synchronization of the Work in
    timed-relation with a moving image ("synching") will be considered an
    Adaptation for the purpose of this License.
 b. "Collection" means a collection of literary or artistic works, such as
    encyclopedias and anthologies, or performances, phonograms or
    broadcasts, or other works or subject matter other than works listed
    in Section 1(f) below, which, by reason of the selection and
    arrangement of their contents, constitute intellectual creations, in
    which the Work is included in its entirety in unmodified form along
    with one or more other contributions, each constituting separate and
    independent works in themselves, which together are assembled into a
    collective whole. A work that constitutes a Collection will not be
    considered an Adaptation (as defined above) for the purposes of this
    License.
 c. "Distribute" means to make available to the public the original and
    copies of the Work or Adaptation, as appropriate, through sale or
    other transfer of ownership.
 d. "Licensor" means the individual, individuals, entity or entities that
    offer(s) the Work under the terms of this License.
 e. "Original Author" means, in the case of a literary or artistic work,
    the individual, individuals, entity or entities who created the Work
    or if no individual or entity can be identified, the publisher; and in
    addition (i) in the case of a performance the actors, singers,
    musicians, dancers, and other persons who act, sing, deliver, declaim,
    play in, interpret or otherwise perform literary or artistic works or
    expressions of folklore; (ii) in the case of a phonogram the producer
    being the person or legal entity who first fixes the sounds of a
    performance or other sounds; and, (iii) in the case of broadcasts, the
    organization that transmits the broadcast.
 f. "Work" means the literary and/or artistic work offered under the terms
    of this License including without limitation any production in the
    literary, scientific and artistic domain, whatever may be the mode or
    form of its expression including digital form, such as a book,
    pamphlet and other writing; a lecture, address, sermon or other work
    of the same nature; a dramatic or dramatico-musical work; a
    choreographic work or entertainment in dumb show; a musical
    composition with or without words; a cinematographic work to which are
    assimilated works expressed by a process analogous to cinematography;
    a work of drawing, painting, architecture, sculpture, engraving or
    lithography; a photographic work to which are assimilated works
    expressed by a process analogous to photography; a work of applied
    art; an illustration, map, plan, sketch or three-dimensional work
    relative to geography, topography, architecture or science; a
    performance; a broadcast; a phonogram; a compilation of data to the
    extent it is protected as a copyrightable work; or a work performed by
    a variety or circus performer to the extent it is not otherwise
    considered a literary or artistic work.
 g. "You" means an individual or entity exercising rights under this
    License who has not previously violated the terms of this License with
    respect to the Work, or who has received express permission from the
    Licensor to exercise rights under this License despite a previous
    violation.
 h. "Publicly Perform" means to perform public recitations of the Work and
    to communicate to the public those public recitations, by any means or
    process, including by wire or wireless means or public digital
    performances; to make available to the public Works in such a way that
    members of the public may access these Works from a place and at a
    place individually chosen by them; to perform the Work to the public
    by any means or process and the communication to the public of the
    performances of the Work, including by public digital performance; to
    broadcast and rebroadcast the Work by any means including signs,
    sounds or images.
 i. "Reproduce" means to make copies of the Work by any means including
    without limitation by sound or visual recordings and the right of
    fixation and reproducing fixations of the Work, including storage of a
    protected performance or phonogram in digital form or other electronic
    medium.

2. Fair Dealing Rights. Nothing in this License is intended to reduce,
limit, or restrict any uses free from copyright or rights arising from
limitations or exceptions that are provided for in connection with the
copyright protection under copyright law or other applicable laws.

3. License Grant. Subject to the terms and conditions of this License,
Licensor hereby grants You a worldwide, royalty-free, non-exclusive,
perpetual (for the duration of the applicable copyright) license to
exercise the rights in the Work as stated below:

 a. to Reproduce the Work, to incorporate the Work into one or more
    Collections, and to Reproduce the Work as incorporated in the
    Collections;
 b. to create and Reproduce Adaptations provided that any such Adaptation,
    including any translation in any medium, takes reasonable steps to
    clearly label, demarcate or otherwise identify that changes were made
    to the original Work. For example, a translation could be marked "The
    original work was translated from English to Spanish," or a
    modification could indicate "The original work has been modified.";
 c. to Distribute and Publicly Perform the Work including as incorporated
    in Collections; and,
 d. to Distribute and Publicly Perform Adaptations.
 e. For the avoidance of doubt:

     i. Non-waivable Compulsory License Schemes. In those jurisdictions in
        which the right to collect royalties through any statutory or
        compulsory licensing scheme cannot be waived, the Licensor
        reserves the exclusive right to collect such royalties for any
        exercise by You of the rights granted under this License;
    ii. Waivable Compulsory License Schemes. In those jurisdictions in
        which the right to collect royalties through any statutory or
        compulsory licensing scheme can be waived, the Licensor waives the
        exclusive right to collect such royalties for any exercise by You
        of the rights granted under this License; and,
   iii. Voluntary License Schemes. The Licensor waives the right to
        collect royalties, whether individually or, in the event that the
        Licensor is a member of a collecting society that administers
        voluntary licensing schemes, via that society, from any exercise
        by You of the rights granted under this License.

The above rights may be exercised in all media and formats whether now
known or hereafter devised. The above rights include the right to make
such modifications as are technically necessary to exercise the rights in
other media and formats. Subject to Section 8(f), all rights not expressly
granted by Licensor are hereby reserved.

4. Restrictions. The license granted in Section 3 above is expressly made
subject to and limited by the following restrictions:

 a. You may Distribute or Publicly Perform the Work only under the terms
    of this License. You must include a copy of, or the Uniform Resource
    Identifier (URI) for, this License with every copy of the Work You
    Distribute or Publicly Perform. You may not offer or impose any terms
    on the Work that restrict the terms of this License or the ability of
    the recipient of the Work to exercise the rights granted to that
    recipient under the terms of the License. You may not sublicense the
    Work. You must keep intact all notices that refer to this License and
    to the disclaimer of warranties with every copy of the Work You
    Distribute or Publicly Perform. When You Distribute or Publicly
    Perform the Work, You may not impose any effective technological
    measures on the Work that restrict the ability of a recipient of the
    Work from You to exercise the rights granted to that recipient under
    the terms of the License. This Section 4(a) applies to the Work as
    incorporated in a Collection, but this does not require the Collection
    apart from the Work itself to be made subject to the terms of this
    License. If You create a Collection, upon notice from any Licensor You
    must, to the extent practicable, remove from the Collection any credit
    as required by Section 4(b), as requested. If You create an
    Adaptation, upon notice from any Licensor You must, to the extent
    practicable, remove from the Adaptation any credit as required by
    Section 4(b), as requested.
 b. If You Distribute, or Publicly Perform the Work or any Adaptations or
    Collections, You must, unless a request has been made pursuant to
    Section 4(a), keep intact all copyright notices for the Work and
    provide, reasonable to the medium or means You are utilizing: (i) the
    name of the Original Author (or pseudonym, if applicable) if supplied,
    and/or if the Original Author and/or Licensor designate another party
    or parties (e.g., a sponsor institute, publishing entity, journal) for
    attribution ("Attribution Parties") in Licensor's copyright notice,
    terms of service or by other reasonable means, the name of such party
    or parties; (ii) the title of the Work if supplied; (iii) to the
    extent reasonably practicable, the URI, if any, that Licensor
    specifies to be associated with the Work, unless such URI does not
    refer to the copyright notice or licensing information for the Work;
    and (iv) , consistent with Section 3(b), in the case of an Adaptation,
    a credit identifying the use of the Work in the Adaptation (e.g.,
    "French translation of the Work by Original Author," or "Screenplay
    based on original Work by Original Author"). The credit required by
    this Section 4 (b) may be implemented in any reasonable manner;
    provided, however, that in the case of a Adaptation or Collection, at
    a minimum such credit will appear, if a credit for all contributing
    authors of the Adaptation or Collection appears, then as part of these
    credits and in a manner at least as prominent as the credits for the
    other contributing authors. For the avoidance of doubt, You may only
    use the credit required by this Section for the purpose of attribution
    in the manner set out above and, by exercising Your rights under this
    License, You may not implicitly or explicitly assert or imply any
    connection with, sponsorship or endorsement by the Original Author,
    Licensor and/or Attribution Parties, as appropriate, of You or Your
    use of the Work, without the separate, express prior written
    permission of the Original Author, Licensor and/or Attribution
    Parties.
 c. Except as otherwise agreed in writing by the Licensor or as may be
    otherwise permitted by applicable law, if You Reproduce, Distribute or
    Publicly Perform the Work either by itself or as part of any
    Adaptations or Collections, You must not distort, mutilate, modify or
    take other derogatory action in relation to the Work which would be
    prejudicial to the Original Author's honor or reputation. Licensor
    agrees that in those jurisdictions (e.g. Japan), in which any exercise
    of the right granted in Section 3(b) of this License (the right to
    make Adaptations) would be deemed to be a distortion, mutilation,
    modification or other derogatory action prejudicial to the Original
    Author's honor and reputation, the Licensor will waive or not assert,
    as appropriate, this Section, to the fullest extent permitted by the
    applicable national law, to enable You to reasonably exercise Your
    right under Section 3(b) of this License (right to make Adaptations)
    but not otherwise.

5. Representations, Warranties and Disclaimer

UNLESS OTHERWISE MUTUALLY AGREED TO BY THE PARTIES IN WRITING, LICENSOR
OFFERS THE WORK AS-IS AND MAKES NO REPRESENTATIONS OR WARRANTIES OF ANY
KIND CONCERNING THE WORK, EXPRESS, IMPLIED, STATUTORY OR OTHERWISE,
INCLUDING, WITHOUT LIMITATION, WARRANTIES OF TITLE, MERCHANTIBILITY,
FITNESS FOR A PARTICULAR PURPOSE, NONINFRINGEMENT, OR THE ABSENCE OF
LATENT OR OTHER DEFECTS, ACCURACY, OR THE PRESENCE OF ABSENCE OF ERRORS,
WHETHER OR NOT DISCOVERABLE. SOME JURISDICTIONS DO NOT ALLOW THE EXCLUSION
OF IMPLIED WARRANTIES, SO SUCH EXCLUSION MAY NOT APPLY TO YOU.

6. Limitation on Liability. EXCEPT TO THE EXTENT REQUIRED BY APPLICABLE
LAW, IN NO EVENT WILL LICENSOR BE LIABLE TO YOU ON ANY LEGAL THEORY FOR
ANY SPECIAL, INCIDENTAL, CONSEQUENTIAL, PUNITIVE OR EXEMPLARY DAMAGES
ARISING OUT OF THIS LICENSE OR THE USE OF THE WORK, EVEN IF LICENSOR HAS
BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

7. Termination

 a. This License and the rights granted hereunder will terminate
    automatically upon any breach by You of the terms of this License.
    Individuals or entities who have received Adaptations or Collections
    from You under this License, however, will not have their licenses
    terminated provided such individuals or entities remain in full
    compliance with those licenses. Sections 1, 2, 5, 6, 7, and 8 will
    survive any termination of this License.
 b. Subject to the above terms and conditions, the license granted here is
    perpetual (for the duration of the applicable copyright in the Work).
    Notwithstanding the above, Licensor reserves the right to release the
    Work under different license terms or to stop distributing the Work at
    any time; provided, however that any such election will not serve to
    withdraw this License (or any other license that has been, or is
    required to be, granted under the terms of this License), and this
    License will continue in full force and effect unless terminated as
    stated above.

8. Miscellaneous

 a. Each time You Distribute or Publicly Perform the Work or a Collection,
    the Licensor offers to the recipient a license to the Work on the same
    terms and conditions as the license granted to You under this License.
 b. Each time You Distribute or Publicly Perform an Adaptation, Licensor
    offers to the recipient a license to the original Work on the same
    terms and conditions as the license granted to You under this License.
 c. If any provision of this License is invalid or unenforceable under
    applicable law, it shall not affect the validity or enforceability of
    the remainder of the terms of this License, and without further action
    by the parties to this agreement, such provision shall be reformed to
    the minimum extent necessary to make such provision valid and
    enforceable.
 d. No term or provision of this License shall be deemed waived and no
    breach consented to unless such waiver or consent shall be in writing
    and signed by the party to be charged with such waiver or consent.
 e. This License constitutes the entire agreement between the parties with
    respect to the Work licensed here. There are no understandings,
    agreements or representations with respect to the Work not specified
    here. Licensor shall not be bound by any additional provisions that
    may appear in any communication from You. This License may not be
    modified without the mutual written agreement of the Licensor and You.
 f. The rights granted under, and the subject matter referenced, in this
    License were drafted utilizing the terminology of the Berne Convention
    for the Protection of Literary and Artistic Works (as amended on
    September 28, 1979), the Rome Convention of 1961, the WIPO Copyright
    Treaty of 1996, the WIPO Performances and Phonograms Treaty of 1996
    and the Universal Copyright Convention (as revised on July 24, 1971).
    These rights and subject matter take effect in the relevant
    jurisdiction in which the License terms are sought to be enforced
    according to the corresponding provisions of the implementation of
    those treaty provisions in the applicable national law. If the
    standard suite of rights granted under applicable copyright law
    includes additional rights not granted under this License, such
    additional rights are deemed to be included in the License; this
    License is not intended to restrict the license of any rights under
    applicable law.


Creative Commons Notice

    Creative Commons is not a party to this License, and makes no warranty
    whatsoever in connection with the Work. Creative Commons will not be
    liable to You or any party on any legal theory for any damages
    whatsoever, including without limitation any general, special,
    incidental or consequential damages arising in connection to this
    license. Notwithstanding the foregoing two (2) sentences, if Creative
    Commons has expressly identified itself as the Licensor hereunder, it
    shall have all rights and obligations of Licensor.

    Except for the limited purpose of indicating to the public that the
    Work is licensed under the CCPL, Creative Commons does not authorize
    the use by either party of the trademark "Creative Commons" or any
    related trademark or logo of Creative Commons without the prior
    written consent of Creative Commons. Any permitted use will be in
    compliance with Creative Commons' then-current trademark usage
    guidelines, as may be published on its website or otherwise made
    available upon request from time to time. For the avoidance of doubt,
    this trademark restriction does not form part of this License.

    Creative Commons may be contacted at https://creativecommons.org/.

===============================================================================

The Go Programming Language
https://golang.org/LICENSE

Copyright (c) 2009 The Go Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

===============================================================================

The Rust Programming Language
https://github.com/rust-lang/rust/blob/master/LICENSE-MIT

The full standard MIT terms are reproduced in section "license-mit" of this document.

===============================================================================

The Rust Programming Language
https://github.com/rust-lang/rust/blob/master/LICENSE-APACHE

                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

<a id="cargo-notice-079"></a>
#### N079 — crypto-common@0.1.7

Источник: https://static.crates.io/crates/crypto-common/crypto-common-0.1.7.crate

```text
Copyright (c) 2021 RustCrypto Developers
```

<a id="cargo-notice-080"></a>
#### N080 — crypto-common@0.2.2

Источник: https://static.crates.io/crates/crypto-common/crypto-common-0.2.2.crate

```text
Copyright (c) 2021-2026 RustCrypto Developers
```

<a id="cargo-notice-081"></a>
#### N081 — ctor@1.0.13, link-section@0.19.3

Источник: https://static.crates.io/crates/ctor/ctor-1.0.13.crate, https://static.crates.io/crates/link-section/link-section-0.19.3.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Matt Mastracci <matthew@mastracci.com>
```

<a id="cargo-notice-082"></a>
#### N082 — ctutils@0.4.2

Источник: https://static.crates.io/crates/ctutils/ctutils-0.4.2.crate

```text
Copyright (c) 2025-2026 The RustCrypto Project Developers
```

<a id="cargo-notice-083"></a>
#### N083 — data-encoding@2.9.0

Источник: https://static.crates.io/crates/data-encoding/data-encoding-2.9.0.crate

```text
Copyright (c) 2015-2020 Julien Cretin
Copyright (c) 2017-2020 Google Inc.
```

<a id="cargo-notice-084"></a>
#### N084 — data-url@0.3.2, idna@1.1.0, percent-encoding@2.3.2, url@2.5.9

Источник: https://static.crates.io/crates/data-url/data-url-0.3.2.crate, https://static.crates.io/crates/idna/idna-1.1.0.crate, https://static.crates.io/crates/percent-encoding/percent-encoding-2.3.2.crate, https://static.crates.io/crates/url/url-2.5.9.crate

```text
Copyright (c) 2013-2025 The rust-url developers
```

<a id="cargo-notice-085"></a>
#### N085 — deranged@0.5.5

Источник: https://static.crates.io/crates/deranged/deranged-0.5.5.crate

```text
Copyright 2024 Jacob Pratt et al.
```

<a id="cargo-notice-086"></a>
#### N086 — deranged@0.5.5

Источник: https://static.crates.io/crates/deranged/deranged-0.5.5.crate

```text
Copyright (c) 2024 Jacob Pratt et al.
```

<a id="cargo-notice-087"></a>
#### N087 — derive_more@2.1.1

Источник: https://static.crates.io/crates/derive_more/derive_more-2.1.1.crate

```text
Copyright (c) 2016 Jelte Fennema
```

<a id="cargo-notice-088"></a>
#### N088 — digest@0.10.7, hmac@0.12.1, hmac@0.13.0

Источник: https://static.crates.io/crates/digest/digest-0.10.7.crate, https://static.crates.io/crates/hmac/hmac-0.12.1.crate, https://static.crates.io/crates/hmac/hmac-0.13.0.crate

```text
Copyright (c) 2017 Artyom Pavlov
```

<a id="cargo-notice-089"></a>
#### N089 — digest@0.11.3

Источник: https://static.crates.io/crates/digest/digest-0.11.3.crate

```text
Copyright (c) 2017-2025 RustCrypto Developers
Copyright (c) 2017 Artyom Pavlov
```

<a id="cargo-notice-090"></a>
#### N090 — dirs-sys@0.4.1, dirs-sys@0.5.0, dirs@5.0.1, dirs@7.0.0

Источник: https://static.crates.io/crates/dirs-sys/dirs-sys-0.4.1.crate, https://static.crates.io/crates/dirs-sys/dirs-sys-0.5.0.crate, https://static.crates.io/crates/dirs/dirs-5.0.1.crate, https://static.crates.io/crates/dirs/dirs-7.0.0.crate

```text
Copyright (c) 2018-2019 dirs-rs contributors
```

<a id="cargo-notice-091"></a>
#### N091 — dlib@0.5.3

Источник: https://static.crates.io/crates/dlib/dlib-0.5.3.crate

```text
Copyright (c) 2015 Victor Berger
```

<a id="cargo-notice-092"></a>
#### N092 — downcast-rs@1.2.1

Источник: https://static.crates.io/crates/downcast-rs/downcast-rs-1.2.1.crate

```text
Copyright (c) 2020 Ashish Myles and contributors
```

<a id="cargo-notice-093"></a>
#### N093 — either@1.15.0, itertools@0.13.0, itertools@0.14.0

Источник: https://static.crates.io/crates/either/either-1.15.0.crate, https://static.crates.io/crates/itertools/itertools-0.13.0.crate, https://static.crates.io/crates/itertools/itertools-0.14.0.crate

```text
Copyright (c) 2015
```

<a id="cargo-notice-094"></a>
#### N094 — encoding_rs@0.8.35

Источник: https://static.crates.io/crates/encoding_rs/encoding_rs-0.8.35.crate

```text
encoding_rs is copyright Mozilla Foundation.

Licensed under the Apache License, Version 2.0
<LICENSE-APACHE or
https://www.apache.org/licenses/LICENSE-2.0> or the MIT
license <LICENSE-MIT or https://opensource.org/licenses/MIT>,
at your option. All files in the project carrying such
notice may not be copied, modified, or distributed except
according to those terms.

This crate includes data derived from the data files supplied
with the WHATWG Encoding Standard, which, when incorporated into
source code, are licensed under the BSD 3-Clause License
<LICENSE-WHATWG>.

Test code within encoding_rs is dedicated to the Public Domain when so
designated (see the individual files for PD/CC0-dedicated sections).
```

<a id="cargo-notice-095"></a>
#### N095 — encoding_rs@0.8.35, utf8_iter@1.0.4

Источник: https://static.crates.io/crates/encoding_rs/encoding_rs-0.8.35.crate, https://static.crates.io/crates/utf8_iter/utf8_iter-1.0.4.crate

```text
Copyright Mozilla Foundation
```

<a id="cargo-notice-096"></a>
#### N096 — encoding_rs@0.8.35

Источник: https://static.crates.io/crates/encoding_rs/encoding_rs-0.8.35.crate

```text
Copyright © WHATWG (Apple, Google, Mozilla, Microsoft).
```

<a id="cargo-notice-097"></a>
#### N097 — endi@1.1.1

Источник: https://static.crates.io/crates/endi/endi-1.1.1.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Zeeshan Ali Khan <zeenix@gmail.com>
```

<a id="cargo-notice-098"></a>
#### N098 — enum-iterator@2.3.0

Источник: https://static.crates.io/crates/enum-iterator/enum-iterator-2.3.0.crate

```text
BSD Zero Clause License

Copyright (c) 2018 Stephane Raux
```

<a id="cargo-notice-099"></a>
#### N099 — enumflags2@0.7.12

Источник: https://static.crates.io/crates/enumflags2/enumflags2-0.7.12.crate

```text
Copyright 2017-2023 Maik Klein, Maja Kądziołka
```

<a id="cargo-notice-100"></a>
#### N100 — enumflags2@0.7.12

Источник: https://static.crates.io/crates/enumflags2/enumflags2-0.7.12.crate

```text
Copyright (c) 2017-2023 Maik Klein, Maja Kądziołka
```

<a id="cargo-notice-101"></a>
#### N101 — equivalent@1.0.2

Источник: https://static.crates.io/crates/equivalent/equivalent-1.0.2.crate

```text
Copyright (c) 2016--2023
```

<a id="cargo-notice-102"></a>
#### N102 — errno@0.3.14

Источник: https://static.crates.io/crates/errno/errno-0.3.14.crate

```text
Copyright (c) 2014 Chris Wong
```

<a id="cargo-notice-103"></a>
#### N103 — etagere@0.2.15

Источник: https://static.crates.io/crates/etagere/etagere-0.2.15.crate

```text
Copyright 2020 Nicolas Silva
```

<a id="cargo-notice-104"></a>
#### N104 — etagere@0.2.15

Источник: https://static.crates.io/crates/etagere/etagere-0.2.15.crate

```text
Copyright (c) 2020 Nicolas Silva
```

<a id="cargo-notice-105"></a>
#### N105 — exr@1.74.2

Источник: https://static.crates.io/crates/exr/exr-1.74.2.crate

```text
# Licenses

This Rust implementation of the OpenEXR image format
and the exrs crate are not affiliated with the 
[OpenEXR project](https://www.openexr.com/) or the 
[ACADEMY SOFTWARE FOUNDATION](https://www.aswf.io/).


## The OpenEXR Image Format: [BSD-3-Clause](https://github.com/AcademySoftwareFoundation/openexr/blob/master/LICENSE.md)
Copyright (c) Contributors to the OpenEXR Project. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## The `exrs` Project, and independent Rust implementation of the official OpenEXR Image Format: Also [BSD-3-Clause](https://github.com/AcademySoftwareFoundation/openexr/blob/master/LICENSE.md)
Copyright (c) Contributors to the exrs Project. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-notice-106"></a>
#### N106 — fax@0.2.7

Источник: https://static.crates.io/crates/fax/fax-0.2.7.crate

```text
Copyright © 2021 The pdf-rs contributers.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-107"></a>
#### N107 — fdeflate@0.3.7, image@0.25.10

Источник: https://static.crates.io/crates/fdeflate/fdeflate-0.3.7.crate, https://static.crates.io/crates/image/image-0.25.10.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
The image-rs Developers
```

<a id="cargo-notice-108"></a>
#### N108 — filedescriptor@0.8.3

Источник: https://static.crates.io/crates/filedescriptor/filedescriptor-0.8.3.crate

```text
Copyright (c) 2018 Wez Furlong
```

<a id="cargo-notice-109"></a>
#### N109 — flate2@1.1.10

Источник: https://static.crates.io/crates/flate2/flate2-1.1.10.crate

```text
Copyright (c) 2014-2026 Alex Crichton
```

<a id="cargo-notice-110"></a>
#### N110 — float-cmp@0.9.0

Источник: https://static.crates.io/crates/float-cmp/float-cmp-0.9.0.crate

```text
Copyright (c) 2014-2020 Optimal Computing (NZ) Ltd
```

<a id="cargo-notice-111"></a>
#### N111 — float-ord@0.3.2

Источник: https://static.crates.io/crates/float-ord/float-ord-0.3.2.crate

```text
Copyright (c) 2015 The rust-float-ord Developers
```

<a id="cargo-notice-112"></a>
#### N112 — float_next_after@1.0.0

Источник: https://static.crates.io/crates/float_next_after/float_next_after-1.0.0.crate

```text
Copyright (c) 2020 Scripta Qumranica Electronica

Created by Bronson Brown-deVost
```

<a id="cargo-notice-113"></a>
#### N113 — fluent-uri@0.1.4

Источник: https://static.crates.io/crates/fluent-uri/fluent-uri-0.1.4.crate

```text
Copyright (c) 2021 Scallop Ye
```

<a id="cargo-notice-114"></a>
#### N114 — flume@0.12.0

Источник: https://static.crates.io/crates/flume/flume-0.12.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Joshua Barretto <joshua.s.barretto@gmail.com>
```

<a id="cargo-notice-115"></a>
#### N115 — fnv@1.0.7

Источник: https://static.crates.io/crates/fnv/fnv-1.0.7.crate

```text
Copyright (c) 2017 Contributors
```

<a id="cargo-notice-116"></a>
#### N116 — foldhash@0.2.0

Источник: https://static.crates.io/crates/foldhash/foldhash-0.2.0.crate

```text
Copyright (c) 2024 Orson Peters
```

<a id="cargo-notice-117"></a>
#### N117 — font-types@0.11.3, read-fonts@0.37.0, skrifa@0.40.0

Источник: https://static.crates.io/crates/font-types/font-types-0.11.3.crate, https://static.crates.io/crates/read-fonts/read-fonts-0.37.0.crate, https://static.crates.io/crates/skrifa/skrifa-0.40.0.crate

```text
Copyright 2019 Colin Rothfels
```

<a id="cargo-notice-118"></a>
#### N118 — font-types@0.11.3, read-fonts@0.37.0, skrifa@0.40.0

Источник: https://static.crates.io/crates/font-types/font-types-0.11.3.crate, https://static.crates.io/crates/read-fonts/read-fonts-0.37.0.crate, https://static.crates.io/crates/skrifa/skrifa-0.40.0.crate

```text
Copyright (c) 2019 Colin Rothfels
```

<a id="cargo-notice-119"></a>
#### N119 — font-types@0.12.5, read-fonts@0.41.0, skrifa@0.44.0

Источник: https://static.crates.io/crates/font-types/font-types-0.12.5.crate, https://static.crates.io/crates/read-fonts/read-fonts-0.41.0.crate, https://static.crates.io/crates/skrifa/skrifa-0.44.0.crate

```text
Copyright 2019 Fontations Developers
```

<a id="cargo-notice-120"></a>
#### N120 — font-types@0.12.5, read-fonts@0.41.0, skrifa@0.44.0

Источник: https://static.crates.io/crates/font-types/font-types-0.12.5.crate, https://static.crates.io/crates/read-fonts/read-fonts-0.41.0.crate, https://static.crates.io/crates/skrifa/skrifa-0.44.0.crate

```text
Copyright (c) 2019 Fontations Developers
```

<a id="cargo-notice-121"></a>
#### N121 — fontconfig-parser@0.5.8

Источник: https://static.crates.io/crates/fontconfig-parser/fontconfig-parser-0.5.8.crate

```text
Copyright (c) 2021 Riey
```

<a id="cargo-notice-122"></a>
#### N122 — fontdb@0.23.0, unicode-bidi-mirroring@0.4.0, unicode-ccc@0.4.0

Источник: https://static.crates.io/crates/fontdb/fontdb-0.23.0.crate, https://static.crates.io/crates/unicode-bidi-mirroring/unicode-bidi-mirroring-0.4.0.crate, https://static.crates.io/crates/unicode-ccc/unicode-ccc-0.4.0.crate

```text
Copyright (c) 2020 Yevhenii Reizner
```

<a id="cargo-notice-123"></a>
#### N123 — foreign-types-shared@0.1.1, foreign-types-shared@0.3.1, foreign-types@0.3.2, foreign-types@0.5.0

Источник: https://static.crates.io/crates/foreign-types-shared/foreign-types-shared-0.1.1.crate, https://static.crates.io/crates/foreign-types-shared/foreign-types-shared-0.3.1.crate, https://static.crates.io/crates/foreign-types/foreign-types-0.3.2.crate, https://static.crates.io/crates/foreign-types/foreign-types-0.5.0.crate

```text
Copyright (c) 2017 The foreign-types Developers
```

<a id="cargo-notice-124"></a>
#### N124 — form_urlencoded@1.2.3

Источник: https://static.crates.io/crates/form_urlencoded/form_urlencoded-1.2.3.crate

```text
Copyright (c) 2013-2016 The rust-url developers
```

<a id="cargo-notice-125"></a>
#### N125 — freetype-sys@0.20.1

Источник: https://static.crates.io/crates/freetype-sys/freetype-sys-0.20.1.crate

```text
Copyright (c) 2014 PistonDevelopers
```

<a id="cargo-notice-126"></a>
#### N126 — freetype-sys@0.20.1

Источник: https://static.crates.io/crates/freetype-sys/freetype-sys-0.20.1.crate

```text
FREETYPE LICENSES
-----------------

The FreeType  2 font  engine is  copyrighted work  and cannot  be used
legally without  a software  license.  In order  to make  this project
usable to  a vast majority of  developers, we distribute it  under two
mutually exclusive open-source licenses.

This means that *you* must choose  *one* of the two licenses described
below, then obey all its terms and conditions when using FreeType 2 in
any of your projects or products.

  - The FreeType License,  found in the file  `docs/FTL.TXT`, which is
    similar to the  original BSD license *with*  an advertising clause
    that forces  you to explicitly  cite the FreeType project  in your
    product's  documentation.  All  details are  in the  license file.
    This license is suited to products which don't use the GNU General
    Public License.

    Note that  this license  is compatible to  the GNU  General Public
    License version 3, but not version 2.

  - The   GNU   General   Public   License   version   2,   found   in
    `docs/GPLv2.TXT`  (any  later  version  can  be  used  also),  for
    programs  which  already  use  the  GPL.  Note  that  the  FTL  is
    incompatible with GPLv2 due to its advertisement clause.

The contributed  BDF and PCF  drivers come  with a license  similar to
that  of the  X Window  System.   It is  compatible to  the above  two
licenses (see files `src/bdf/README`  and `src/pcf/README`).  The same
holds   for   the   source    code   files   `src/base/fthash.c`   and
`include/freetype/internal/fthash.h`; they were part of the BDF driver
in earlier FreeType versions.

The gzip  module uses the  zlib license (see  `src/gzip/zlib.h`) which
too is compatible to the above two licenses.

The files `src/autofit/ft-hb.c` and `src/autofit/ft-hb.h` contain code
taken almost  verbatim from the  HarfBuzz file `hb-ft.cc`,  which uses
the 'Old MIT' license, compatible to the above two licenses.

The  MD5 checksum  support  (only used  for  debugging in  development
builds) is in the public domain.


--- end of LICENSE.TXT ---
```

<a id="cargo-notice-127"></a>
#### N127 — freetype-sys@0.20.1

Источник: https://static.crates.io/crates/freetype-sys/freetype-sys-0.20.1.crate

```text
The FreeType Project LICENSE
                    ----------------------------

                            2006-Jan-27

                    Copyright 1996-2002, 2006 by
          David Turner, Robert Wilhelm, and Werner Lemberg



Introduction
============

  The FreeType  Project is distributed in  several archive packages;
  some of them may contain, in addition to the FreeType font engine,
  various tools and  contributions which rely on, or  relate to, the
  FreeType Project.

  This  license applies  to all  files found  in such  packages, and
  which do not  fall under their own explicit  license.  The license
  affects  thus  the  FreeType   font  engine,  the  test  programs,
  documentation and makefiles, at the very least.

  This  license   was  inspired  by  the  BSD,   Artistic,  and  IJG
  (Independent JPEG  Group) licenses, which  all encourage inclusion
  and  use of  free  software in  commercial  and freeware  products
  alike.  As a consequence, its main points are that:

    o We don't promise that this software works. However, we will be
      interested in any kind of bug reports. (`as is' distribution)

    o You can  use this software for whatever you  want, in parts or
      full form, without having to pay us. (`royalty-free' usage)

    o You may not pretend that  you wrote this software.  If you use
      it, or  only parts of it,  in a program,  you must acknowledge
      somewhere  in  your  documentation  that  you  have  used  the
      FreeType code. (`credits')

  We  specifically  permit  and  encourage  the  inclusion  of  this
  software, with  or without modifications,  in commercial products.
  We  disclaim  all warranties  covering  The  FreeType Project  and
  assume no liability related to The FreeType Project.


  Finally,  many  people  asked  us  for  a  preferred  form  for  a
  credit/disclaimer to use in compliance with this license.  We thus
  encourage you to use the following text:

   """
    Portions of this software are copyright © <year> The FreeType
    Project (www.freetype.org).  All rights reserved.
   """

  Please replace <year> with the value from the FreeType version you
  actually use.


Legal Terms
===========

0. Definitions
--------------

  Throughout this license,  the terms `package', `FreeType Project',
  and  `FreeType  archive' refer  to  the  set  of files  originally
  distributed  by the  authors  (David Turner,  Robert Wilhelm,  and
  Werner Lemberg) as the `FreeType Project', be they named as alpha,
  beta or final release.

  `You' refers to  the licensee, or person using  the project, where
  `using' is a generic term including compiling the project's source
  code as  well as linking it  to form a  `program' or `executable'.
  This  program is  referred to  as  `a program  using the  FreeType
  engine'.

  This  license applies  to all  files distributed  in  the original
  FreeType  Project,   including  all  source   code,  binaries  and
  documentation,  unless  otherwise  stated   in  the  file  in  its
  original, unmodified form as  distributed in the original archive.
  If you are  unsure whether or not a particular  file is covered by
  this license, you must contact us to verify this.

  The FreeType  Project is copyright (C) 1996-2000  by David Turner,
  Robert Wilhelm, and Werner Lemberg.  All rights reserved except as
  specified below.

1. No Warranty
--------------

  THE FREETYPE PROJECT  IS PROVIDED `AS IS' WITHOUT  WARRANTY OF ANY
  KIND, EITHER  EXPRESS OR IMPLIED,  INCLUDING, BUT NOT  LIMITED TO,
  WARRANTIES  OF  MERCHANTABILITY   AND  FITNESS  FOR  A  PARTICULAR
  PURPOSE.  IN NO EVENT WILL ANY OF THE AUTHORS OR COPYRIGHT HOLDERS
  BE LIABLE  FOR ANY DAMAGES CAUSED  BY THE USE OR  THE INABILITY TO
  USE, OF THE FREETYPE PROJECT.

2. Redistribution
-----------------

  This  license  grants  a  worldwide, royalty-free,  perpetual  and
  irrevocable right  and license to use,  execute, perform, compile,
  display,  copy,   create  derivative  works   of,  distribute  and
  sublicense the  FreeType Project (in  both source and  object code
  forms)  and  derivative works  thereof  for  any  purpose; and  to
  authorize others  to exercise  some or all  of the  rights granted
  herein, subject to the following conditions:

    o Redistribution of  source code  must retain this  license file
      (`FTL.TXT') unaltered; any  additions, deletions or changes to
      the original  files must be clearly  indicated in accompanying
      documentation.   The  copyright   notices  of  the  unaltered,
      original  files must  be  preserved in  all  copies of  source
      files.

    o Redistribution in binary form must provide a  disclaimer  that
      states  that  the software is based in part of the work of the
      FreeType Team,  in  the  distribution  documentation.  We also
      encourage you to put an URL to the FreeType web page  in  your
      documentation, though this isn't mandatory.

  These conditions  apply to any  software derived from or  based on
  the FreeType Project,  not just the unmodified files.   If you use
  our work, you  must acknowledge us.  However, no  fee need be paid
  to us.

3. Advertising
--------------

  Neither the  FreeType authors and  contributors nor you  shall use
  the name of the  other for commercial, advertising, or promotional
  purposes without specific prior written permission.

  We suggest,  but do not require, that  you use one or  more of the
  following phrases to refer  to this software in your documentation
  or advertising  materials: `FreeType Project',  `FreeType Engine',
  `FreeType library', or `FreeType Distribution'.

  As  you have  not signed  this license,  you are  not  required to
  accept  it.   However,  as  the FreeType  Project  is  copyrighted
  material, only  this license, or  another one contracted  with the
  authors, grants you  the right to use, distribute,  and modify it.
  Therefore,  by  using,  distributing,  or modifying  the  FreeType
  Project, you indicate that you understand and accept all the terms
  of this license.

4. Contacts
-----------

  There are two mailing lists related to FreeType:

    o freetype@nongnu.org

      Discusses general use and applications of FreeType, as well as
      future and  wanted additions to the  library and distribution.
      If  you are looking  for support,  start in  this list  if you
      haven't found anything to help you in the documentation.

    o freetype-devel@nongnu.org

      Discusses bugs,  as well  as engine internals,  design issues,
      specific licenses, porting, etc.

  Our home page can be found at

    https://www.freetype.org


--- end of FTL.TXT ---
```

<a id="cargo-notice-128"></a>
#### N128 — futf@0.1.5, tendril@0.4.3

Источник: https://static.crates.io/crates/futf/futf-0.1.5.crate, https://static.crates.io/crates/tendril/tendril-0.4.3.crate

```text
Copyright (c) 2015 Keegan McAllister
```

<a id="cargo-notice-129"></a>
#### N129 — futures-channel@0.3.34, futures-core@0.3.34, futures-executor@0.3.34, futures-io@0.3.34, futures-sink@0.3.34, futures-task@0.3.34, futures-util@0.3.34, futures@0.3.34

Источник: https://static.crates.io/crates/futures-channel/futures-channel-0.3.34.crate, https://static.crates.io/crates/futures-core/futures-core-0.3.34.crate, https://static.crates.io/crates/futures-executor/futures-executor-0.3.34.crate, https://static.crates.io/crates/futures-io/futures-io-0.3.34.crate, https://static.crates.io/crates/futures-sink/futures-sink-0.3.34.crate, https://static.crates.io/crates/futures-task/futures-task-0.3.34.crate, https://static.crates.io/crates/futures-util/futures-util-0.3.34.crate, https://static.crates.io/crates/futures/futures-0.3.34.crate

```text
Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors
```

<a id="cargo-notice-130"></a>
#### N130 — futures-intrusive@0.5.0

Источник: https://static.crates.io/crates/futures-intrusive/futures-intrusive-0.5.0.crate

```text
Copyright (c) 2019 Matthias Einwag
```

<a id="cargo-notice-131"></a>
#### N131 — generic-array@0.14.7

Источник: https://static.crates.io/crates/generic-array/generic-array-0.14.7.crate

```text
Copyright (c) 2015 Bartłomiej Kamiński
```

<a id="cargo-notice-132"></a>
#### N132 — getrandom@0.2.16

Источник: https://static.crates.io/crates/getrandom/getrandom-0.2.16.crate

```text
Copyright (c) 2018-2024 The rust-random Project Developers
Copyright (c) 2014 The Rust Project Developers
```

<a id="cargo-notice-133"></a>
#### N133 — getrandom@0.3.4

Источник: https://static.crates.io/crates/getrandom/getrandom-0.3.4.crate

```text
Copyright (c) 2018-2025 The rust-random Project Developers
Copyright (c) 2014 The Rust Project Developers
```

<a id="cargo-notice-134"></a>
#### N134 — getrandom@0.4.2

Источник: https://static.crates.io/crates/getrandom/getrandom-0.4.2.crate

```text
Copyright (c) 2018-2026 The rust-random Project Developers
Copyright (c) 2014 The Rust Project Developers
```

<a id="cargo-notice-135"></a>
#### N135 — gif@0.13.3, gif@0.14.2, png@0.17.16, png@0.18.1

Источник: https://static.crates.io/crates/gif/gif-0.13.3.crate, https://static.crates.io/crates/gif/gif-0.14.2.crate, https://static.crates.io/crates/png/png-0.17.16.crate, https://static.crates.io/crates/png/png-0.18.1.crate

```text
Copyright (c) 2015 nwin
```

<a id="cargo-notice-136"></a>
#### N136 — gimli@0.34.0, unicode-bidi@0.3.18, unicode-id@0.3.7, unicode-properties@0.1.4, unicode-segmentation@1.13.3, unicode-width@0.2.2

Источник: https://static.crates.io/crates/gimli/gimli-0.34.0.crate, https://static.crates.io/crates/unicode-bidi/unicode-bidi-0.3.18.crate, https://static.crates.io/crates/unicode-id/unicode-id-0.3.7.crate, https://static.crates.io/crates/unicode-properties/unicode-properties-0.1.4.crate, https://static.crates.io/crates/unicode-segmentation/unicode-segmentation-1.13.3.crate, https://static.crates.io/crates/unicode-width/unicode-width-0.2.2.crate

```text
Copyright (c) 2015 The Rust Project Developers
```

<a id="cargo-notice-137"></a>
#### N137 — glow@0.17.0

Источник: https://static.crates.io/crates/glow/glow-0.17.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Joshua Groves <josh@joshgroves.com>
Dzmitry Malyshau <kvarkus@gmail.com>
```

<a id="cargo-notice-138"></a>
#### N138 — gpu-allocator@0.28.0

Источник: https://static.crates.io/crates/gpu-allocator/gpu-allocator-0.28.0.crate

```text
Copyright 2021 Traverse Research B.V.
```

<a id="cargo-notice-139"></a>
#### N139 — gpu-allocator@0.28.0

Источник: https://static.crates.io/crates/gpu-allocator/gpu-allocator-0.28.0.crate

```text
Copyright (c) 2021 Traverse Research B.V.
```

<a id="cargo-notice-140"></a>
#### N140 — gpui-base@0.10.0, gpui-component@0.10.0, gpui-kit-assets@0.10.0, gpui-kit@0.10.0

Источник: https://raw.githubusercontent.com/longbridge/gpui-kit/f697c3133d55c64fa8a5b67926147fb3dadd276d/LICENSE-APACHE, https://static.crates.io/crates/gpui-base/gpui-base-0.10.0.crate, https://static.crates.io/crates/gpui-component/gpui-component-0.10.0.crate

```text
Copyright 2024 - 2026 Longbridge <https://longbridge.com>

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.


                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.
```

<a id="cargo-notice-141"></a>
#### N141 — gpui-kit-assets@0.10.0

Источник: https://static.crates.io/crates/gpui-kit-assets/gpui-kit-assets-0.10.0.crate

```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis
```

<a id="cargo-notice-142"></a>
#### N142 — gpui-pre-apple@0.3.12, gpui-pre-collections@0.3.12, gpui-pre-http-client@0.3.12, gpui-pre-linux@0.3.12, gpui-pre-macos@0.3.12, gpui-pre-platform@0.3.12, gpui-pre-refineable@0.3.12, gpui-pre-scheduler@0.3.12, gpui-pre-shared-string@0.3.12, gpui-pre-sum-tree@0.3.12, gpui-pre-util@0.3.12, gpui-pre-wgpu@0.3.12, gpui-pre-windows@0.3.12, gpui-pre-ztracing@0.3.12, gpui-pre@0.3.12

Источник: https://static.crates.io/crates/gpui-pre-apple/gpui-pre-apple-0.3.12.crate, https://static.crates.io/crates/gpui-pre-collections/gpui-pre-collections-0.3.12.crate, https://static.crates.io/crates/gpui-pre-http-client/gpui-pre-http-client-0.3.12.crate, https://static.crates.io/crates/gpui-pre-linux/gpui-pre-linux-0.3.12.crate, https://static.crates.io/crates/gpui-pre-macos/gpui-pre-macos-0.3.12.crate, https://static.crates.io/crates/gpui-pre-platform/gpui-pre-platform-0.3.12.crate, https://static.crates.io/crates/gpui-pre-refineable/gpui-pre-refineable-0.3.12.crate, https://static.crates.io/crates/gpui-pre-scheduler/gpui-pre-scheduler-0.3.12.crate, https://static.crates.io/crates/gpui-pre-shared-string/gpui-pre-shared-string-0.3.12.crate, https://static.crates.io/crates/gpui-pre-sum-tree/gpui-pre-sum-tree-0.3.12.crate, https://static.crates.io/crates/gpui-pre-util/gpui-pre-util-0.3.12.crate, https://static.crates.io/crates/gpui-pre-wgpu/gpui-pre-wgpu-0.3.12.crate, https://static.crates.io/crates/gpui-pre-windows/gpui-pre-windows-0.3.12.crate, https://static.crates.io/crates/gpui-pre-ztracing/gpui-pre-ztracing-0.3.12.crate, https://static.crates.io/crates/gpui-pre/gpui-pre-0.3.12.crate

```text
Copyright 2022 - 2025 Zed Industries, Inc.


   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at


       http://www.apache.org/licenses/LICENSE-2.0


   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.




Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/


   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.
```

<a id="cargo-notice-143"></a>
#### N143 — h2@0.4.20

Источник: https://static.crates.io/crates/h2/h2-0.4.20.crate

```text
Copyright (c) 2017 h2 authors
```

<a id="cargo-notice-144"></a>
#### N144 — half@2.7.1

Источник: https://static.crates.io/crates/half/half-2.7.1.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Kathryn Long <squeeself@gmail.com>
```

<a id="cargo-notice-145"></a>
#### N145 — harfrust@0.5.2

Источник: https://static.crates.io/crates/harfrust/harfrust-0.5.2.crate

```text
## License


HarfRust is licensed under the **MIT** license.

HarfBuzz is [licensed](https://github.com/harfbuzz/harfbuzz/blob/main/COPYING) under the **Old MIT**

[1]: https://docs.google.com/document/d/1_VgObf6Je0J8byMLsi7HCQHnKo2emGnx_ib_sHo-bt4/preview
[2]: https://docs.google.com/document/d/1aH_waagdEM5UhslQxCeFEb82ECBhPlZjy5_MwLNLBYo/preview
[3]: https://docs.google.com/spreadsheets/d/1lyPPZHXIF8gE0Tpx7_IscwhwaZa4KOpdt7vnV0jQT9o/preview
```

<a id="cargo-notice-146"></a>
#### N146 — harfrust@0.5.2, rustybuzz@0.20.1

Источник: https://raw.githubusercontent.com/harfbuzz/harfrust/efdae3142ab76a2f1524d72cff9e3dfdc5afd7ca/LICENSE, https://static.crates.io/crates/rustybuzz/rustybuzz-0.20.1.crate

```text
Copyright (c) HarfBuzz developers
Copyright (c) 2020 Yevhenii Reizner
```

<a id="cargo-notice-147"></a>
#### N147 — hash32@0.3.1

Источник: https://static.crates.io/crates/hash32/hash32-0.3.1.crate

```text
Copyright (c) 2018 Jorge Aparicio
```

<a id="cargo-notice-148"></a>
#### N148 — hashlink@0.11.1

Источник: https://static.crates.io/crates/hashlink/hashlink-0.11.1.crate

```text
This work is derived in part from the `linked-hash-map` crate, Copyright (c)
2015 The Rust Project Developers
```

<a id="cargo-notice-149"></a>
#### N149 — heapless@0.9.3

Источник: https://static.crates.io/crates/heapless/heapless-0.9.3.crate

```text
Copyright (c) 2017 Jorge Aparicio
```

<a id="cargo-notice-150"></a>
#### N150 — hex@0.4.3

Источник: https://static.crates.io/crates/hex/hex-0.4.3.crate

```text
Copyright (c) 2013-2014 The Rust Project Developers.
Copyright (c) 2015-2020 The rust-hex Developers
```

<a id="cargo-notice-151"></a>
#### N151 — hkdf@0.12.4, hkdf@0.13.0

Источник: https://static.crates.io/crates/hkdf/hkdf-0.12.4.crate, https://static.crates.io/crates/hkdf/hkdf-0.13.0.crate

```text
Copyright (c) 2015-2018 Vlad Filippov
Copyright (c) 2018-2021 RustCrypto Developers
```

<a id="cargo-notice-152"></a>
#### N152 — html5ever@0.27.0, markup5ever@0.12.1, markup5ever_rcdom@0.3.0, xml5ever@0.18.1

Источник: https://static.crates.io/crates/html5ever/html5ever-0.27.0.crate, https://static.crates.io/crates/markup5ever/markup5ever-0.12.1.crate, https://static.crates.io/crates/markup5ever_rcdom/markup5ever_rcdom-0.3.0.crate, https://static.crates.io/crates/xml5ever/xml5ever-0.18.1.crate

```text
Copyright (c) 2014 The html5ever Project Developers
```

<a id="cargo-notice-153"></a>
#### N153 — http@1.4.0

Источник: https://static.crates.io/crates/http/http-1.4.0.crate

```text
Copyright 2017 http-rs authors
```

<a id="cargo-notice-154"></a>
#### N154 — http@1.4.0

Источник: https://static.crates.io/crates/http/http-1.4.0.crate

```text
Copyright (c) 2017 http-rs authors
```

<a id="cargo-notice-155"></a>
#### N155 — http-body@1.0.1

Источник: https://static.crates.io/crates/http-body/http-body-1.0.1.crate

```text
Copyright (c) 2019-2024 Sean McArthur & Hyper Contributors
```

<a id="cargo-notice-156"></a>
#### N156 — http-body-util@0.1.3

Источник: https://static.crates.io/crates/http-body-util/http-body-util-0.1.3.crate

```text
Copyright (c) 2019-2025 Sean McArthur & Hyper Contributors
```

<a id="cargo-notice-157"></a>
#### N157 — httparse@1.10.1, num_cpus@1.17.0

Источник: https://static.crates.io/crates/httparse/httparse-1.10.1.crate, https://static.crates.io/crates/num_cpus/num_cpus-1.17.0.crate

```text
Copyright (c) 2015-2025 Sean McArthur
```

<a id="cargo-notice-158"></a>
#### N158 — httpdate@1.0.3

Источник: https://static.crates.io/crates/httpdate/httpdate-1.0.3.crate

```text
Copyright (c) 2016 Pyfisch
```

<a id="cargo-notice-159"></a>
#### N159 — hyper@1.12.0

Источник: https://static.crates.io/crates/hyper/hyper-1.12.0.crate

```text
Copyright (c) 2014-2026 Sean McArthur
```

<a id="cargo-notice-160"></a>
#### N160 — hyper-rustls@0.27.9, rustls-native-certs@0.8.3, rustls@0.23.39

Источник: https://static.crates.io/crates/hyper-rustls/hyper-rustls-0.27.9.crate, https://static.crates.io/crates/rustls-native-certs/rustls-native-certs-0.8.3.crate, https://static.crates.io/crates/rustls/rustls-0.23.39.crate

```text
ISC License (ISC)
Copyright (c) 2016, Joseph Birr-Pixton <jpixton@gmail.com>
```

<a id="cargo-notice-161"></a>
#### N161 — hyper-rustls@0.27.9, rustls-native-certs@0.8.3, rustls@0.23.39

Источник: https://static.crates.io/crates/hyper-rustls/hyper-rustls-0.27.9.crate, https://static.crates.io/crates/rustls-native-certs/rustls-native-certs-0.8.3.crate, https://static.crates.io/crates/rustls/rustls-0.23.39.crate

```text
Copyright (c) 2016 Joseph Birr-Pixton <jpixton@gmail.com>
```

<a id="cargo-notice-162"></a>
#### N162 — hyper-timeout@0.5.2

Источник: https://static.crates.io/crates/hyper-timeout/hyper-timeout-0.5.2.crate

```text
Copyright (c) 2016 The weldr Project Developers
```

<a id="cargo-notice-163"></a>
#### N163 — hyper-util@0.1.18

Источник: https://static.crates.io/crates/hyper-util/hyper-util-0.1.18.crate

```text
Copyright (c) 2023-2025 Sean McArthur
```

<a id="cargo-notice-164"></a>
#### N164 — iana-time-zone@0.1.64

Источник: https://static.crates.io/crates/iana-time-zone/iana-time-zone-0.1.64.crate

```text
Copyright 2020 Andrew Straw
```

<a id="cargo-notice-165"></a>
#### N165 — iana-time-zone@0.1.64

Источник: https://static.crates.io/crates/iana-time-zone/iana-time-zone-0.1.64.crate

```text
Copyright (c) 2020 Andrew D. Straw
```

<a id="cargo-notice-166"></a>
#### N166 — icu_collections@2.4.0, icu_locale_core@2.4.0, icu_locale_fallback@2.4.0, icu_locale_fallback_data@2.4.0, icu_normalizer@2.4.0, icu_normalizer_data@2.4.0, icu_properties@2.4.0, icu_properties_data@2.4.0, icu_provider@2.4.0, icu_segmenter@2.4.0, icu_segmenter_data@2.4.0, litemap@0.8.1, potential_utf@0.1.4, tinystr@0.8.5, writeable@0.6.4, yoke@0.8.4, zerofrom@0.1.6, zerotrie@0.2.5, zerovec@0.11.9

Источник: https://static.crates.io/crates/icu_collections/icu_collections-2.4.0.crate, https://static.crates.io/crates/icu_locale_core/icu_locale_core-2.4.0.crate, https://static.crates.io/crates/icu_locale_fallback/icu_locale_fallback-2.4.0.crate, https://static.crates.io/crates/icu_locale_fallback_data/icu_locale_fallback_data-2.4.0.crate, https://static.crates.io/crates/icu_normalizer/icu_normalizer-2.4.0.crate, https://static.crates.io/crates/icu_normalizer_data/icu_normalizer_data-2.4.0.crate, https://static.crates.io/crates/icu_properties/icu_properties-2.4.0.crate, https://static.crates.io/crates/icu_properties_data/icu_properties_data-2.4.0.crate, https://static.crates.io/crates/icu_provider/icu_provider-2.4.0.crate, https://static.crates.io/crates/icu_segmenter/icu_segmenter-2.4.0.crate, https://static.crates.io/crates/icu_segmenter_data/icu_segmenter_data-2.4.0.crate, https://static.crates.io/crates/litemap/litemap-0.8.1.crate, https://static.crates.io/crates/potential_utf/potential_utf-0.1.4.crate, https://static.crates.io/crates/tinystr/tinystr-0.8.5.crate, https://static.crates.io/crates/writeable/writeable-0.6.4.crate, https://static.crates.io/crates/yoke/yoke-0.8.4.crate, https://static.crates.io/crates/zerofrom/zerofrom-0.1.6.crate, https://static.crates.io/crates/zerotrie/zerotrie-0.2.5.crate, https://static.crates.io/crates/zerovec/zerovec-0.11.9.crate

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2020-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
```

<a id="cargo-notice-167"></a>
#### N167 — idna_adapter@1.2.1

Источник: https://static.crates.io/crates/idna_adapter/idna_adapter-1.2.1.crate

```text
Copyright (c) The rust-url developers
```

<a id="cargo-notice-168"></a>
#### N168 — image-webp@0.2.4, serde_json@1.0.154

Источник: https://static.crates.io/crates/image-webp/image-webp-0.2.4.crate, https://static.crates.io/crates/serde_json/serde_json-1.0.154.crate

```text
The published Cargo.toml declares MIT OR Apache-2.0. A separately named author/copyright notice was not supplied in the inspected package metadata and legal files.
```

<a id="cargo-notice-169"></a>
#### N169 — imagesize@0.13.0, imagesize@0.14.0

Источник: https://static.crates.io/crates/imagesize/imagesize-0.13.0.crate, https://static.crates.io/crates/imagesize/imagesize-0.14.0.crate

```text
Copyright (c) 2017 Maiddog
```

<a id="cargo-notice-170"></a>
#### N170 — indexmap@2.14.2

Источник: https://static.crates.io/crates/indexmap/indexmap-2.14.2.crate

```text
Copyright (c) 2016--2017
```

<a id="cargo-notice-171"></a>
#### N171 — inotify-sys@0.1.8, inotify@0.11.5

Источник: https://static.crates.io/crates/inotify-sys/inotify-sys-0.1.8.crate, https://static.crates.io/crates/inotify/inotify-0.11.5.crate

```text
Copyright (c) Hanno Braun and contributors
```

<a id="cargo-notice-172"></a>
#### N172 — inout@0.1.4

Источник: https://static.crates.io/crates/inout/inout-0.1.4.crate

```text
Copyright (c) 2022 The RustCrypto Project Developers
Copyright (c) 2022 Artyom Pavlov
```

<a id="cargo-notice-173"></a>
#### N173 — inout@0.2.5

Источник: https://static.crates.io/crates/inout/inout-0.2.5.crate

```text
Copyright (c) 2022-2025 The RustCrypto Project Developers
Copyright (c) 2022 Artyom Pavlov
```

<a id="cargo-notice-174"></a>
#### N174 — instant@0.1.13

Источник: https://static.crates.io/crates/instant/instant-0.1.13.crate

```text
Main developer:
    * Sébastien Crozet <developer@crozet.re>
```

<a id="cargo-notice-175"></a>
#### N175 — instant@0.1.13

Источник: https://static.crates.io/crates/instant/instant-0.1.13.crate

```text
Copyright (c) 2019, Sébastien Crozet
All rights reserved.
```

<a id="cargo-notice-176"></a>
#### N176 — ipnet@2.12.0

Источник: https://static.crates.io/crates/ipnet/ipnet-2.12.0.crate

```text
Copyright 2017 Juniper Networks, Inc.
```

<a id="cargo-notice-177"></a>
#### N177 — iri-string@0.7.12

Источник: https://static.crates.io/crates/iri-string/iri-string-0.7.12.crate

```text
Copyright 2019-2024 YOSHIOKA Takuma
```

<a id="cargo-notice-178"></a>
#### N178 — is-docker@0.2.0, is-wsl@0.4.0

Источник: https://static.crates.io/crates/is-docker/is-docker-0.2.0.crate, https://static.crates.io/crates/is-wsl/is-wsl-0.4.0.crate

```text
Copyright (c) 2023 Sean Larkin
```

<a id="cargo-notice-179"></a>
#### N179 — khronos-egl@6.0.0

Источник: https://static.crates.io/crates/khronos-egl/khronos-egl-6.0.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Timothée Haudebourg <author@haudebourg.net>
Sean Kerr <sean@metatomic.io>
```

<a id="cargo-notice-180"></a>
#### N180 — kurbo@0.11.3, kurbo@0.13.1, polycool@0.4.0

Источник: https://static.crates.io/crates/kurbo/kurbo-0.11.3.crate, https://static.crates.io/crates/kurbo/kurbo-0.13.1.crate, https://static.crates.io/crates/polycool/polycool-0.4.0.crate

```text
Copyright (c) 2018 Raph Levien
```

<a id="cargo-notice-181"></a>
#### N181 — lalrpop-util@0.23.2

Источник: https://static.crates.io/crates/lalrpop-util/lalrpop-util-0.23.2.crate

```text
Copyright (c) 2015 The LALRPOP Project Developers
```

<a id="cargo-notice-182"></a>
#### N182 — lazy_static@1.5.0, pathfinder_simd@0.5.6, rayon-core@1.13.0, rayon@1.12.0

Источник: https://raw.githubusercontent.com/servo/pathfinder/6c3c0466f451c5bd2007087728cd168798cd64e8/LICENSE-MIT, https://static.crates.io/crates/lazy_static/lazy_static-1.5.0.crate, https://static.crates.io/crates/rayon-core/rayon-core-1.13.0.crate, https://static.crates.io/crates/rayon/rayon-1.12.0.crate

```text
Copyright (c) 2010 The Rust Project Developers
```

<a id="cargo-notice-183"></a>
#### N183 — lebe@0.5.3

Источник: https://static.crates.io/crates/lebe/lebe-0.5.3.crate

```text
Copyright (c) 2022 Contributors to the lebe Project. All rights reserved.
```

<a id="cargo-notice-184"></a>
#### N184 — libc@0.2.186

Источник: https://static.crates.io/crates/libc/libc-0.2.186.crate

```text
Copyright (c) The Rust Project Developers
```

<a id="cargo-notice-185"></a>
#### N185 — libloading@0.8.9

Источник: https://static.crates.io/crates/libloading/libloading-0.8.9.crate

```text
Copyright © 2015, Simonas Kazlauskas
```

<a id="cargo-notice-186"></a>
#### N186 — libm@0.2.16

Источник: https://static.crates.io/crates/libm/libm-0.2.16.crate

```text
rust-lang/libm as a whole is available for use under the MIT license:

------------------------------------------------------------------------------
The full standard MIT terms are reproduced in section "license-mit" of this document.
------------------------------------------------------------------------------

As a contributor, you agree that your code can be used under either the MIT
license or the Apache-2.0 license:

------------------------------------------------------------------------------
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
------------------------------------------------------------------------------

This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------

Copyright notices are retained in src/* files where relevant.
```

<a id="cargo-notice-187"></a>
#### N187 — libsqlite3-sys@0.30.1

Источник: https://static.crates.io/crates/libsqlite3-sys/libsqlite3-sys-0.30.1.crate

```text
Copyright (c) 2014-2021 The rusqlite developers
```

<a id="cargo-notice-188"></a>
#### N188 — libsqlite3-sys@0.30.1

Источник: https://static.crates.io/crates/libsqlite3-sys/libsqlite3-sys-0.30.1.crate

```text
Copyright (c) 2008-2020 Zetetic LLC
All rights reserved.
```

<a id="cargo-notice-189"></a>
#### N189 — linebender_resource_handle@0.1.1

Источник: https://static.crates.io/crates/linebender_resource_handle/linebender_resource_handle-0.1.1.crate

```text
# This is the list of Raw Resource Handle's significant contributors.
#
# This does not necessarily list everyone who has contributed code,
# especially since many employees of one corporation may be contributing.
# To see the full list of contributors, see the revision history in
# source control.
Google LLC
Chad Brokaw
```

<a id="cargo-notice-190"></a>
#### N190 — linux-raw-sys@0.12.1

Источник: https://static.crates.io/crates/linux-raw-sys/linux-raw-sys-0.12.1.crate

```text
Short version for non-lawyers:

`linux-raw-sys` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `linux-raw-sys` project are retained by their contributors.
No copyright assignment is required to contribute to the `linux-raw-sys`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `linux-raw-sys`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
```

<a id="cargo-notice-191"></a>
#### N191 — lock_api@0.4.14, parking_lot@0.12.5, parking_lot_core@0.9.12, thread_local@1.1.9

Источник: https://static.crates.io/crates/lock_api/lock_api-0.4.14.crate, https://static.crates.io/crates/parking_lot/parking_lot-0.12.5.crate, https://static.crates.io/crates/parking_lot_core/parking_lot_core-0.9.12.crate, https://static.crates.io/crates/thread_local/thread_local-1.1.9.crate

```text
Copyright (c) 2016 The Rust Project Developers
```

<a id="cargo-notice-192"></a>
#### N192 — logos@0.16.1

Источник: https://static.crates.io/crates/logos/logos-0.16.1.crate

```text
Copyright 2018 Maciej Hirsz <maciej.hirsz@gmail.com>
```

<a id="cargo-notice-193"></a>
#### N193 — logos@0.16.1

Источник: https://static.crates.io/crates/logos/logos-0.16.1.crate

```text
Copyright (c) 2018 Maciej Hirsz <maciej.hirsz@gmail.com>
```

<a id="cargo-notice-194"></a>
#### N194 — lsp-types@0.97.0

Источник: https://static.crates.io/crates/lsp-types/lsp-types-0.97.0.crate

```text
Copyright (c) 2016 Markus Westerlind
```

<a id="cargo-notice-195"></a>
#### N195 — lyon@1.0.19, lyon_algorithms@1.0.22, lyon_geom@1.0.20, lyon_path@1.0.19, lyon_tessellation@1.0.23

Источник: https://raw.githubusercontent.com/nical/lyon/56219c95c658d4f39de7b190d98e57d5773ba241/LICENSE-MIT, https://raw.githubusercontent.com/nical/lyon/db98d26a1a90076a7a894262dcb51117eef643c8/LICENSE-MIT

```text
Copyright (c) 2013 Nicolas Silva
```

<a id="cargo-notice-196"></a>
#### N196 — lyon@1.0.19, lyon_algorithms@1.0.22, lyon_geom@1.0.20, lyon_path@1.0.19, lyon_tessellation@1.0.23

Источник: https://raw.githubusercontent.com/nical/lyon/56219c95c658d4f39de7b190d98e57d5773ba241/LICENSE-APACHE, https://raw.githubusercontent.com/nical/lyon/db98d26a1a90076a7a894262dcb51117eef643c8/LICENSE-APACHE

```text
Copyright 2016 Nicolas Silva
```

<a id="cargo-notice-197"></a>
#### N197 — mac@0.1.1

Источник: https://static.crates.io/crates/mac/mac-0.1.1.crate

```text
## License


MIT/Apache-2.0, like rust itself
```

<a id="cargo-notice-198"></a>
#### N198 — mach2@0.6.0

Источник: https://static.crates.io/crates/mach2/mach2-0.6.0.crate

```text
Copyright (c) 2019 Nick Fitzgerald, 2021 Yuki Okushi
All rights reserved.
```

<a id="cargo-notice-199"></a>
#### N199 — mach2@0.6.0

Источник: https://static.crates.io/crates/mach2/mach2-0.6.0.crate

```text
Copyright (c) 2019 Nick Fitzgerald, 2021 Yuki Okushi
```

<a id="cargo-notice-200"></a>
#### N200 — markdown@1.0.0

Источник: https://static.crates.io/crates/markdown/markdown-1.0.0.crate

```text
(The MIT License)

Copyright (c) 2022 Titus Wormer <tituswormer@gmail.com>

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
'Software'), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED 'AS IS', WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-201"></a>
#### N201 — markup5ever_rcdom@0.3.0

Источник: https://static.crates.io/crates/markup5ever_rcdom/markup5ever_rcdom-0.3.0.crate

```text
Copyright (c) 2006-2013 James Graham, Geoffrey Sneddon, and
other contributors
```

<a id="cargo-notice-202"></a>
#### N202 — markup5ever_rcdom@0.3.0

Источник: https://static.crates.io/crates/markup5ever_rcdom/markup5ever_rcdom-0.3.0.crate

```text
Copyright © 2009/2021 Andrey Vlasovskikh

Permission is hereby granted, free of charge, to any person obtaining a copy of this
software and associated documentation files (the "Software"), to deal in the Software
without restriction, including without limitation the rights to use, copy, modify,
merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
PURPOSE AND NON-INFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT
OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-203"></a>
#### N203 — markup5ever_rcdom@0.3.0

Источник: https://static.crates.io/crates/markup5ever_rcdom/markup5ever_rcdom-0.3.0.crate

```text
Copyright (c) 2006-2013 James Graham, Geoffrey Sneddon and
other contributors
```

<a id="cargo-notice-204"></a>
#### N204 — matchers@0.2.0, sharded-slab@0.1.7

Источник: https://static.crates.io/crates/matchers/matchers-0.2.0.crate, https://static.crates.io/crates/sharded-slab/sharded-slab-0.1.7.crate

```text
Copyright (c) 2019 Eliza Weisman
```

<a id="cargo-notice-205"></a>
#### N205 — matchit@0.8.4

Источник: https://static.crates.io/crates/matchit/matchit-0.8.4.crate

```text
Copyright (c) 2022 Ibraheem Ahmed
```

<a id="cargo-notice-206"></a>
#### N206 — matchit@0.8.4

Источник: https://static.crates.io/crates/matchit/matchit-0.8.4.crate

```text
BSD 3-Clause License

Copyright (c) 2013, Julien Schmidt
All rights reserved.
```

<a id="cargo-notice-207"></a>
#### N207 — md-5@0.10.6, sha2@0.10.9

Источник: https://static.crates.io/crates/md-5/md-5-0.10.6.crate, https://static.crates.io/crates/sha2/sha2-0.10.9.crate

```text
Copyright (c) 2006-2009 Graydon Hoare
Copyright (c) 2009-2013 Mozilla Foundation
Copyright (c) 2016 Artyom Pavlov
```

<a id="cargo-notice-208"></a>
#### N208 — memmap2@0.9.11

Источник: https://static.crates.io/crates/memmap2/memmap2-0.9.11.crate

```text
Copyright (c) 2020 Yevhenii Reizner
Copyright (c) 2015 Dan Burkert
```

<a id="cargo-notice-209"></a>
#### N209 — mime@0.3.17

Источник: https://static.crates.io/crates/mime/mime-0.3.17.crate

```text
Copyright (c) 2014 Sean McArthur
```

<a id="cargo-notice-210"></a>
#### N210 — miniz_oxide@0.8.9, miniz_oxide@0.9.1

Источник: https://static.crates.io/crates/miniz_oxide/miniz_oxide-0.8.9.crate, https://static.crates.io/crates/miniz_oxide/miniz_oxide-0.9.1.crate

```text
Copyright 2013-2014 RAD Game Tools and Valve Software
Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
Copyright (c) 2017 Frommi
Copyright (c) 2017-2024 oyvindln
```

<a id="cargo-notice-211"></a>
#### N211 — miniz_oxide@0.8.9, miniz_oxide@0.9.1

Источник: https://static.crates.io/crates/miniz_oxide/miniz_oxide-0.8.9.crate, https://static.crates.io/crates/miniz_oxide/miniz_oxide-0.9.1.crate

```text
Copyright 2013-2014 RAD Game Tools and Valve Software
Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
Copyright (c) 2020 Frommi
Copyright (c) 2017-2024 oyvindln
```

<a id="cargo-notice-212"></a>
#### N212 — mio@1.2.0

Источник: https://static.crates.io/crates/mio/mio-1.2.0.crate

```text
Copyright (c) 2014 Carl Lerche and other MIO contributors
```

<a id="cargo-notice-213"></a>
#### N213 — moxcms@0.8.1, pxfm@0.1.30

Источник: https://static.crates.io/crates/moxcms/moxcms-0.8.1.crate, https://static.crates.io/crates/pxfm/pxfm-0.1.30.crate

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2024 Radzivon Bartoshyk

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

<a id="cargo-notice-214"></a>
#### N214 — moxcms@0.8.1, pxfm@0.1.30

Источник: https://static.crates.io/crates/moxcms/moxcms-0.8.1.crate, https://static.crates.io/crates/pxfm/pxfm-0.1.30.crate

```text
Copyright (c) Radzivon Bartoshyk. All rights reserved.
```

<a id="cargo-notice-215"></a>
#### N215 — naga-types@30.0.1, naga@30.0.1, wgpu-core-deps-windows-linux-android@30.0.1, wgpu-core@30.0.1, wgpu-hal@30.0.1, wgpu-naga-bridge@30.0.1, wgpu-types@30.0.1, wgpu@30.0.1

Источник: https://static.crates.io/crates/naga-types/naga-types-30.0.1.crate, https://static.crates.io/crates/naga/naga-30.0.1.crate, https://static.crates.io/crates/wgpu-core-deps-windows-linux-android/wgpu-core-deps-windows-linux-android-30.0.1.crate, https://static.crates.io/crates/wgpu-core/wgpu-core-30.0.1.crate, https://static.crates.io/crates/wgpu-hal/wgpu-hal-30.0.1.crate, https://static.crates.io/crates/wgpu-naga-bridge/wgpu-naga-bridge-30.0.1.crate, https://static.crates.io/crates/wgpu-types/wgpu-types-30.0.1.crate, https://static.crates.io/crates/wgpu/wgpu-30.0.1.crate

```text
Copyright (c) 2025 The gfx-rs developers
```

<a id="cargo-notice-216"></a>
#### N216 — native-tls@0.2.14

Источник: https://static.crates.io/crates/native-tls/native-tls-0.2.14.crate

```text
Copyright (c) 2016 The rust-native-tls Developers
```

<a id="cargo-notice-217"></a>
#### N217 — new_debug_unreachable@1.0.6, ordered-float@5.5.0

Источник: https://static.crates.io/crates/new_debug_unreachable/new_debug_unreachable-1.0.6.crate, https://static.crates.io/crates/ordered-float/ordered-float-5.5.0.crate

```text
Copyright (c) 2015 Jonathan Reem
```

<a id="cargo-notice-218"></a>
#### N218 — nix@0.32.0

Источник: https://static.crates.io/crates/nix/nix-0.32.0.crate

```text
Copyright (c) 2015 Carl Lerche + nix-rust Authors
```

<a id="cargo-notice-219"></a>
#### N219 — notify@8.2.1

Источник: https://static.crates.io/crates/notify/notify-8.2.1.crate

```text
Creative Commons CC0 1.0 Universal

<<beginOptional;name=ccOptionalIntro>> CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE LEGAL SERVICES. DISTRIBUTION OF THIS DOCUMENT DOES NOT CREATE AN ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES REGARDING THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED HEREUNDER, AND DISCLAIMS LIABILITY FOR DAMAGES RESULTING FROM THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED HEREUNDER.  <<endOptional>>

Statement of Purpose

The laws of most jurisdictions throughout the world automatically confer exclusive Copyright and Related Rights (defined below) upon the creator and subsequent owner(s) (each and all, an "owner") of an original work of authorship and/or a database (each, a "Work").

Certain owners wish to permanently relinquish those rights to a Work for the purpose of contributing to a commons of creative, cultural and scientific works ("Commons") that the public can reliably and without fear of later claims of infringement build upon, modify, incorporate in other works, reuse and redistribute as freely as possible in any form whatsoever and for any purposes, including without limitation commercial purposes. These owners may contribute to the Commons to promote the ideal of a free culture and the further production of creative, cultural and scientific works, or to gain reputation or greater distribution for their Work in part through the use and efforts of others.

For these and/or other purposes and motivations, and without any expectation of additional consideration or compensation, the person associating CC0 with a Work (the "Affirmer"), to the extent that he or she is an owner of Copyright and Related Rights in the Work, voluntarily elects to apply CC0 to the Work and publicly distribute the Work under its terms, with knowledge of his or her Copyright and Related Rights in the Work and the meaning and intended legal effect of CC0 on those rights.

1. Copyright and Related Rights. A Work made available under CC0 may be protected by copyright and related or neighboring rights ("Copyright and Related Rights"). Copyright and Related Rights include, but are not limited to, the following:

     i. the right to reproduce, adapt, distribute, perform, display, communicate, and translate a Work;

     ii. moral rights retained by the original author(s) and/or performer(s);

     iii. publicity and privacy rights pertaining to a person's image or likeness depicted in a Work;

     iv. rights protecting against unfair competition in regards to a Work, subject to the limitations in paragraph 4(a), below;

     v. rights protecting the extraction, dissemination, use and reuse of data in a Work;

     vi. database rights (such as those arising under Directive 96/9/EC of the European Parliament and of the Council of 11 March 1996 on the legal protection of databases, and under any national implementation thereof, including any amended or successor version of such directive); and

     vii. other similar, equivalent or corresponding rights throughout the world based on applicable law or treaty, and any national implementations thereof.

2. Waiver. To the greatest extent permitted by, but not in contravention of, applicable law, Affirmer hereby overtly, fully, permanently, irrevocably and unconditionally waives, abandons, and surrenders all of Affirmer's Copyright and Related Rights and associated claims and causes of action, whether now known or unknown (including existing as well as future claims and causes of action), in the Work (i) in all territories worldwide, (ii) for the maximum duration provided by applicable law or treaty (including future time extensions), (iii) in any current or future medium and for any number of copies, and (iv) for any purpose whatsoever, including without limitation commercial, advertising or promotional purposes (the "Waiver"). Affirmer makes the Waiver for the benefit of each member of the public at large and to the detriment of Affirmer's heirs and successors, fully intending that such Waiver shall not be subject to revocation, rescission, cancellation, termination, or any other legal or equitable action to disrupt the quiet enjoyment of the Work by the public as contemplated by Affirmer's express Statement of Purpose.

3. Public License Fallback. Should any part of the Waiver for any reason be judged legally invalid or ineffective under applicable law, then the Waiver shall be preserved to the maximum extent permitted taking into account Affirmer's express Statement of Purpose. In addition, to the extent the Waiver is so judged Affirmer hereby grants to each affected person a royalty-free, non transferable, non sublicensable, non exclusive, irrevocable and unconditional license to exercise Affirmer's Copyright and Related Rights in the Work (i) in all territories worldwide, (ii) for the maximum duration provided by applicable law or treaty (including future time extensions), (iii) in any current or future medium and for any number of copies, and (iv) for any purpose whatsoever, including without limitation commercial, advertising or promotional purposes (the "License"). The License shall be deemed effective as of the date CC0 was applied by Affirmer to the Work. Should any part of the License for any reason be judged legally invalid or ineffective under applicable law, such partial invalidity or ineffectiveness shall not invalidate the remainder of the License, and in such case Affirmer hereby affirms that he or she will not (i) exercise any of his or her remaining Copyright and Related Rights in the Work or (ii) assert any associated claims and causes of action with respect to the Work, in either case contrary to Affirmer's express Statement of Purpose.

4. Limitations and Disclaimers.

     a. No trademark or patent rights held by Affirmer are waived, abandoned, surrendered, licensed or otherwise affected by this document.

     b. Affirmer offers the Work as-is and makes no representations or warranties of any kind concerning the Work, express, implied, statutory or otherwise, including without limitation warranties of title, merchantability, fitness for a particular purpose, non infringement, or the absence of latent or other defects, accuracy, or the present or absence of errors, whether or not discoverable, all to the greatest extent permissible under applicable law.

     c. Affirmer disclaims responsibility for clearing rights of other persons that may apply to the Work or any use thereof, including without limitation any person's Copyright and Related Rights in the Work. Further, Affirmer disclaims responsibility for obtaining any necessary consents, permissions or other rights required for any use of the Work.

     d. Affirmer understands and acknowledges that Creative Commons is not a party to this document and has no duty or obligation with respect to this CC0 or use of the Work.
```

<a id="cargo-notice-220"></a>
#### N220 — notify-rust@4.18.2

Источник: https://static.crates.io/crates/notify-rust/notify-rust-4.18.2.crate

```text
Copyright (c) 2017 Hendrik Sollich
```

<a id="cargo-notice-221"></a>
#### N221 — notify-types@2.2.0

Источник: https://static.crates.io/crates/notify-types/notify-types-2.2.0.crate

```text
Copyright 2023 Notify Contributors
```

<a id="cargo-notice-222"></a>
#### N222 — notify-types@2.2.0

Источник: https://static.crates.io/crates/notify-types/notify-types-2.2.0.crate

```text
Copyright (c) 2023 Notify Contributors
```

<a id="cargo-notice-223"></a>
#### N223 — nu-ansi-term@0.50.3

Источник: https://static.crates.io/crates/nu-ansi-term/nu-ansi-term-0.50.3.crate

```text
Copyright (c) 2014 Benjamin Sago
Copyright (c) 2021-2022 The Nushell Project Developers
```

<a id="cargo-notice-224"></a>
#### N224 — num-conv@0.1.0

Источник: https://static.crates.io/crates/num-conv/num-conv-0.1.0.crate

```text
Copyright 2023 Jacob Pratt
```

<a id="cargo-notice-225"></a>
#### N225 — num-conv@0.1.0

Источник: https://static.crates.io/crates/num-conv/num-conv-0.1.0.crate

```text
Copyright (c) 2023 Jacob Pratt
```

<a id="cargo-notice-226"></a>
#### N226 — objc-sys@0.3.5, objc2-app-kit@0.2.2, objc2-foundation@0.2.2, objc2@0.5.2

Источник: https://github.com/madsmtm/objc2/blob/e282618be4c3a3b9542957e0c8540e9588472ce8/LICENSE.txt, https://raw.githubusercontent.com/madsmtm/objc2/4fc083f1c6d6784577e38b0ee8dbd344481e2fd2/LICENSE.txt, https://raw.githubusercontent.com/madsmtm/objc2/e282618be4c3a3b9542957e0c8540e9588472ce8/LICENSE.txt

```text
Copyright (c) Steven Sheldon
```

<a id="cargo-notice-227"></a>
#### N227 — object@0.40.0

Источник: https://static.crates.io/crates/object/object-0.40.0.crate

```text
Copyright (c) 2015 The Gimli Developers
```

<a id="cargo-notice-228"></a>
#### N228 — once_cell@1.21.4

Источник: https://static.crates.io/crates/once_cell/once_cell-1.21.4.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Aleksey Kladov <aleksey.kladov@gmail.com>
```

<a id="cargo-notice-229"></a>
#### N229 — oo7@0.6.0

Источник: https://static.crates.io/crates/oo7/oo7-0.6.0.crate

```text
Copyright (c) 2022 Bilal Elmoussaoui, Sophie Herold, Maximiliano Sandoval, Dhanuka Warusadura
```

<a id="cargo-notice-230"></a>
#### N230 — open@5.4.5

Источник: https://static.crates.io/crates/open/open-5.4.5.crate

```text
The MIT License (MIT)
=====================

Copyright © `2015` `Sebastian Thiel`

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the “Software”), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-231"></a>
#### N231 — openssl@0.10.75

Источник: https://static.crates.io/crates/openssl/openssl-0.10.75.crate

```text
Copyright 2011-2017 Google Inc.
          2013 Jack Lloyd
          2013-2014 Steven Fackler

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

<a id="cargo-notice-232"></a>
#### N232 — openssl@0.10.75

Источник: https://static.crates.io/crates/openssl/openssl-0.10.75.crate

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "{}"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright {yyyy} {name of copyright owner}

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

<a id="cargo-notice-233"></a>
#### N233 — option-ext@0.2.0

Источник: https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate

```text
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in 
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at https://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
```

<a id="cargo-notice-234"></a>
#### N234 — ordered-stream@0.2.0

Источник: https://static.crates.io/crates/ordered-stream/ordered-stream-0.2.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Daniel De Graaf <code@danieldg.net>
Zeeshan Ali Khan <zeeshanak@gnome.org>
```

<a id="cargo-notice-235"></a>
#### N235 — parking@2.2.1

Источник: https://static.crates.io/crates/parking/parking-2.2.1.crate

```text
===============================================================================

Copyright 2014-2020 The Rust Project Developers

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
```

<a id="cargo-notice-236"></a>
#### N236 — pathfinder_geometry@0.5.1

Источник: https://static.crates.io/crates/pathfinder_geometry/pathfinder_geometry-0.5.1.crate

```text
SOURCE: pathfinder_geometry-0.5.1/src/angle.rs
// pathfinder/geometry/src/angle.rs
//
// Copyright © 2020 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/lib.rs
// pathfinder/geometry/src/lib.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/line_segment.rs
// pathfinder/geometry/src/basic/line_segment.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/rect.rs
// pathfinder/geometry/src/basic/rect.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/transform2d.rs
// pathfinder/geometry/src/basic/transform2d.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/transform3d.rs
// pathfinder/geometry/src/basic/transform3d.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/unit_vector.rs
// pathfinder/geometry/src/unit_vector.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/util.rs
// pathfinder/geometry/src/util.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

SOURCE: pathfinder_geometry-0.5.1/src/vector.rs
// pathfinder/geometry/src/basic/point.rs
//
// Copyright © 2019 The Pathfinder Project Developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.
```

<a id="cargo-notice-237"></a>
#### N237 — pbkdf2@0.12.2

Источник: https://static.crates.io/crates/pbkdf2/pbkdf2-0.12.2.crate

```text
Copyright (c) 2017 Artyom Pavlov
Copyright (c) 2018-2023 The RustCrypto Project Developers
```

<a id="cargo-notice-238"></a>
#### N238 — phf@0.11.3, phf@0.13.1, phf_shared@0.11.3, phf_shared@0.13.1

Источник: https://static.crates.io/crates/phf/phf-0.11.3.crate, https://static.crates.io/crates/phf/phf-0.13.1.crate, https://static.crates.io/crates/phf_shared/phf_shared-0.11.3.crate, https://static.crates.io/crates/phf_shared/phf_shared-0.13.1.crate

```text
Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
```

<a id="cargo-notice-239"></a>
#### N239 — pico-args@0.5.0

Источник: https://static.crates.io/crates/pico-args/pico-args-0.5.0.crate

```text
Copyright (c) 2019 Yevhenii Reizner
```

<a id="cargo-notice-240"></a>
#### N240 — pollster@0.4.0

Источник: https://static.crates.io/crates/pollster/pollster-0.4.0.crate

```text
Copyright (c) 2020-2021 Joshua Barretto
```

<a id="cargo-notice-241"></a>
#### N241 — powerfmt@0.2.0

Источник: https://static.crates.io/crates/powerfmt/powerfmt-0.2.0.crate

```text
Copyright 2023 Jacob Pratt et al.
```

<a id="cargo-notice-242"></a>
#### N242 — powerfmt@0.2.0

Источник: https://static.crates.io/crates/powerfmt/powerfmt-0.2.0.crate

```text
Copyright (c) 2023 Jacob Pratt et al.
```

<a id="cargo-notice-243"></a>
#### N243 — ppv-lite86@0.2.21

Источник: https://static.crates.io/crates/ppv-lite86/ppv-lite86-0.2.21.crate

```text
Copyright 2019 The CryptoCorrosion Contributors
```

<a id="cargo-notice-244"></a>
#### N244 — ppv-lite86@0.2.21

Источник: https://static.crates.io/crates/ppv-lite86/ppv-lite86-0.2.21.crate

```text
Copyright (c) 2019 The CryptoCorrosion Contributors
```

<a id="cargo-notice-245"></a>
#### N245 — precomputed-hash@0.1.1

Источник: https://static.crates.io/crates/precomputed-hash/precomputed-hash-0.1.1.crate

```text
Copyright (c) 2017 Emilio Cobos Álvarez
```

<a id="cargo-notice-246"></a>
#### N246 — presser@0.3.1

Источник: https://static.crates.io/crates/presser/presser-0.3.1.crate

```text
Copyright (c) 2019 Embark Studios
```

<a id="cargo-notice-247"></a>
#### N247 — proc-macro2@1.0.103

Источник: https://static.crates.io/crates/proc-macro2/proc-macro2-1.0.103.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
David Tolnay <dtolnay@gmail.com>
Alex Crichton <alex@alexcrichton.com>
```

<a id="cargo-notice-248"></a>
#### N248 — profiling@1.0.18

Источник: https://static.crates.io/crates/profiling/profiling-1.0.18.crate

```text
## License


Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

The examples directory contains [`NotoSans-Medium.ttf`](https://www.google.com/get/noto/), available under SIL Open Font
License (OFL).

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.

See [LICENSE-APACHE](LICENSE-APACHE) and [LICENSE-MIT](LICENSE-MIT).
```

<a id="cargo-notice-249"></a>
#### N249 — profiling@1.0.18

Источник: https://raw.githubusercontent.com/aclysma/profiling/8271551172eb6fa4cba47369aedd93790c623df9/LICENSE-MIT

```text
Copyright (c) 2020 Philip Degarmo and other contributors
```

<a id="cargo-notice-250"></a>
#### N250 — pulp-wasm-simd-flag@0.1.1, pulp@0.22.3

Источник: https://raw.githubusercontent.com/sarah-quinones/pulp/5eb07fd7b68edf0a5e19f71737d315f72a510295/LICENSE, https://static.crates.io/crates/pulp/pulp-0.22.3.crate

```text
Copyright (c) 2021 sarah
```

<a id="cargo-notice-251"></a>
#### N251 — qoi@0.4.1

Источник: https://static.crates.io/crates/qoi/qoi-0.4.1.crate

```text
Copyright (c) 2022 Ivan Smirnov
```

<a id="cargo-notice-252"></a>
#### N252 — quick-error@2.0.1

Источник: https://static.crates.io/crates/quick-error/quick-error-2.0.1.crate

```text
Copyright (c) 2015 The quick-error Developers
```

<a id="cargo-notice-253"></a>
#### N253 — rand@0.10.3, rand@0.9.2, rand_chacha@0.9.0, rand_core@0.9.3

Источник: https://static.crates.io/crates/rand/rand-0.10.3.crate, https://static.crates.io/crates/rand/rand-0.9.2.crate, https://static.crates.io/crates/rand_chacha/rand_chacha-0.9.0.crate, https://static.crates.io/crates/rand_core/rand_core-0.9.3.crate

```text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.

The Rand project includes code from the Rust project
published under these same licenses.
```

<a id="cargo-notice-254"></a>
#### N254 — rand@0.10.3, rand@0.9.2, rand_chacha@0.9.0, rand_core@0.9.3

Источник: https://static.crates.io/crates/rand/rand-0.10.3.crate, https://static.crates.io/crates/rand/rand-0.9.2.crate, https://static.crates.io/crates/rand_chacha/rand_chacha-0.9.0.crate, https://static.crates.io/crates/rand_core/rand_core-0.9.3.crate

```text
Copyright 2018 Developers of the Rand project
Copyright (c) 2014 The Rust Project Developers
```

<a id="cargo-notice-255"></a>
#### N255 — rand_core@0.10.1

Источник: https://static.crates.io/crates/rand_core/rand_core-0.10.1.crate

```text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
```

<a id="cargo-notice-256"></a>
#### N256 — rand_core@0.10.1

Источник: https://static.crates.io/crates/rand_core/rand_core-0.10.1.crate

```text
Copyright (c) 2018-2026 The Rand Project Developers
```

<a id="cargo-notice-257"></a>
#### N257 — rangemap@1.8.0

Источник: https://static.crates.io/crates/rangemap/rangemap-1.8.0.crate

```text
Copyright 2019-2022 Jeff Parsons, and [contributors](https://github.com/jeffparsons/rangemap/contributors)
```

<a id="cargo-notice-258"></a>
#### N258 — rangemap@1.8.0

Источник: https://static.crates.io/crates/rangemap/rangemap-1.8.0.crate

```text
Copyright 2019 Jeffrey Parsons
```

<a id="cargo-notice-259"></a>
#### N259 — raw-cpuid@11.6.0

Источник: https://static.crates.io/crates/raw-cpuid/raw-cpuid-11.6.0.crate

```text
Gerd Zellweger <mail@gerdzellweger.com>
Bence Meszaros <bence.me@gmail.com>
Rafal Mielniczuk <rafalm3@gmail.com>
Stefan Lankes <slankes@eonerc.rwth-aachen.de>
Mingshen Sun <bob@mssun.me>
Niklas Fiekas <niklas.fiekas@backscattering.de>
Philipp Schuster <phip1611@gmail.com>
Gabriel Majeri <gabriel.majeri6@gmail.com>
Bruce Mitchener <bruce.mitchener@gmail.com>
John Ericson <Ericson2314@Yahoo.com>
Paul Sbarra <Sbarra.Paul@gmail.com>
Pireax <pim.remkes@gmail.com>
Tyler Hall <tylerwhall@gmail.com>
Alex McKenna <alexmckenna@outlook.com>
Benoît du Garreau <bdgdlm@outlook.com>
Colin Finck <mail@colinfinck.de>
Gabriel <g2p.code@gmail.com>
John Bartholomew <jpa.bartholomew@gmail.com>
Nathaniel McCallum <npmccallum@redhat.com>
Olivier Lemasle <o.lemasle@gmail.com>
IsaacDynamo <61521674+IsaacDynamo@users.noreply.github.com>
Zavier Divelbiss <semiviral@gmail.com>
Umio Yasuno <53935716+Umio-Yasuno@users.noreply.github.com>
Matt Keeter <matt.j.keeter@gmail.com>
```

<a id="cargo-notice-260"></a>
#### N260 — raw-cpuid@11.6.0

Источник: https://static.crates.io/crates/raw-cpuid/raw-cpuid-11.6.0.crate

```text
Copyright (c) 2015 Gerd Zellweger
```

<a id="cargo-notice-261"></a>
#### N261 — raw-window-handle@0.6.2

Источник: https://static.crates.io/crates/raw-window-handle/raw-window-handle-0.6.2.crate

```text
Copyright (c) 2019 Osspial
```

<a id="cargo-notice-262"></a>
#### N262 — raw-window-handle@0.6.2

Источник: https://static.crates.io/crates/raw-window-handle/raw-window-handle-0.6.2.crate

```text
Copyright (c) 2020 Osspial
```

<a id="cargo-notice-263"></a>
#### N263 — reborrow@0.5.5

Источник: https://static.crates.io/crates/reborrow/reborrow-0.5.5.crate

```text
Copyright (c) 2022 sarah
```

<a id="cargo-notice-264"></a>
#### N264 — regex-syntax@0.8.8

Источник: https://static.crates.io/crates/regex-syntax/regex-syntax-0.8.8.crate

```text
UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE

Unicode Data Files include all data files under the directories
http://www.unicode.org/Public/, http://www.unicode.org/reports/,
http://www.unicode.org/cldr/data/, http://source.icu-project.org/repos/icu/, and
http://www.unicode.org/utility/trac/browser/.

Unicode Data Files do not include PDF online code charts under the
directory http://www.unicode.org/Public/.

Software includes any source code published in the Unicode Standard
or under the directories
http://www.unicode.org/Public/, http://www.unicode.org/reports/,
http://www.unicode.org/cldr/data/, http://source.icu-project.org/repos/icu/, and
http://www.unicode.org/utility/trac/browser/.

NOTICE TO USER: Carefully read the following legal agreement.
BY DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S
DATA FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"),
YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT.
IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE
THE DATA FILES OR SOFTWARE.

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2018 Unicode, Inc. All rights reserved.
Distributed under the Terms of Use in http://www.unicode.org/copyright.html.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the Unicode data files and any associated documentation
(the "Data Files") or Unicode software and any associated documentation
(the "Software") to deal in the Data Files or Software
without restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, and/or sell copies of
the Data Files or Software, and to permit persons to whom the Data Files
or Software are furnished to do so, provided that either
(a) this copyright and permission notice appear with all copies
of the Data Files or Software, or
(b) this copyright and permission notice appear in associated
Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT OF THIRD PARTY RIGHTS.
IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THE DATA FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder
shall not be used in advertising or otherwise to promote the sale,
use or other dealings in these Data Files or Software without prior
written authorization of the copyright holder.
```

<a id="cargo-notice-265"></a>
#### N265 — renderdoc-sys@1.1.0

Источник: https://static.crates.io/crates/renderdoc-sys/renderdoc-sys-1.1.0.crate

```text
Copyright (c) 2022 Eyal Kalderon
```

<a id="cargo-notice-266"></a>
#### N266 — reqwest@0.13.5

Источник: https://static.crates.io/crates/reqwest/reqwest-0.13.5.crate

```text
Copyright 2016 Sean McArthur
```

<a id="cargo-notice-267"></a>
#### N267 — reqwest@0.13.5

Источник: https://static.crates.io/crates/reqwest/reqwest-0.13.5.crate

```text
Copyright (c) 2016-2026 Sean McArthur
```

<a id="cargo-notice-268"></a>
#### N268 — resvg@0.45.1, resvg@0.46.0, usvg@0.45.1, usvg@0.46.0

Источник: https://static.crates.io/crates/resvg/resvg-0.45.1.crate, https://static.crates.io/crates/resvg/resvg-0.46.0.crate, https://static.crates.io/crates/usvg/usvg-0.45.1.crate, https://static.crates.io/crates/usvg/usvg-0.46.0.crate

```text
Copyright 2017 the Resvg Authors
```

<a id="cargo-notice-269"></a>
#### N269 — rgb@0.8.53

Источник: https://static.crates.io/crates/rgb/rgb-0.8.53.crate

```text
Copyright (c) 2019 Kornel
```

<a id="cargo-notice-270"></a>
#### N270 — ring@0.17.14

Источник: https://static.crates.io/crates/ring/ring-0.17.14.crate

```text
*ring* uses an "ISC" license, like BoringSSL used to use, for new code
files. See LICENSE-other-bits for the text of that license.

See LICENSE-BoringSSL for code that was sourced from BoringSSL under the
Apache 2.0 license. Some code that was sourced from BoringSSL under the ISC
license. In each case, the license info is at the top of the file.

See src/polyfill/once_cell/LICENSE-APACHE and src/polyfill/once_cell/LICENSE-MIT
for the license to code that was sourced from the once_cell project.
```

<a id="cargo-notice-271"></a>
#### N271 — ring@0.17.14

Источник: https://static.crates.io/crates/ring/ring-0.17.14.crate

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   The full standard Apache License 2.0 terms are reproduced in section "license-apache" of this document.

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.


Licenses for support code
-------------------------

Parts of the TLS test suite are under the Go license. This code is not included
in BoringSSL (i.e. libcrypto and libssl) when compiled, however, so
distributing code linked against BoringSSL does not trigger this license:

Copyright (c) 2009 The Go Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.


BoringSSL uses the Chromium test infrastructure to run a continuous build,
trybots etc. The scripts which manage this, and the script for generating build
metadata, are under the Chromium license. Distributing code linked against
BoringSSL does not trigger this license.

Copyright 2015 The Chromium Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-notice-272"></a>
#### N272 — ring@0.17.14

Источник: https://static.crates.io/crates/ring/ring-0.17.14.crate

```text
Copyright 2015-2025 Brian Smith.
```

<a id="cargo-notice-273"></a>
#### N273 — ring@0.17.14

Источник: https://static.crates.io/crates/ring/ring-0.17.14.crate

```text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHOR OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-274"></a>
#### N274 — ring@0.17.14

Источник: https://static.crates.io/crates/ring/ring-0.17.14.crate

```text
The Apache License, Version 2.0 (Apache-2.0)

Copyright 2015-2020 the fiat-crypto authors (see the AUTHORS file)

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

<a id="cargo-notice-275"></a>
#### N275 — ropey@2.0.0-beta.1

Источник: https://static.crates.io/crates/ropey/ropey-2.0.0-beta.1.crate

```text
Copyright (c) 2023 Nathan Vegdahl
```

<a id="cargo-notice-276"></a>
#### N276 — roxmltree@0.20.0, roxmltree@0.21.2, svgtypes@0.15.3, svgtypes@0.16.1, ttf-parser@0.25.1

Источник: https://static.crates.io/crates/roxmltree/roxmltree-0.20.0.crate, https://static.crates.io/crates/roxmltree/roxmltree-0.21.2.crate, https://static.crates.io/crates/svgtypes/svgtypes-0.15.3.crate, https://static.crates.io/crates/svgtypes/svgtypes-0.16.1.crate, https://static.crates.io/crates/ttf-parser/ttf-parser-0.25.1.crate

```text
Copyright (c) 2018 Yevhenii Reizner
```

<a id="cargo-notice-277"></a>
#### N277 — rust-embed-utils@8.13.0, rust-embed@8.13.0

Источник: https://static.crates.io/crates/rust-embed-utils/rust-embed-utils-8.13.0.crate, https://static.crates.io/crates/rust-embed/rust-embed-8.13.0.crate

```text
Copyright (c) 2018 pyros2097
```

<a id="cargo-notice-278"></a>
#### N278 — rust-i18n-support@4.2.4, rust-i18n@4.2.4

Источник: https://raw.githubusercontent.com/longbridge/rust-i18n/5f3ea5ba03395f2f2908e3587e01788cfdfd3555/LICENSE, https://static.crates.io/crates/rust-i18n/rust-i18n-4.2.4.crate

```text
Copyright (c) 2021 Longbridge
```

<a id="cargo-notice-279"></a>
#### N279 — rust-i18n-support@4.2.4

Источник: https://static.crates.io/crates/rust-i18n-support/rust-i18n-support-4.2.4.crate

```text
## License


MIT
```

<a id="cargo-notice-280"></a>
#### N280 — rust_decimal@1.43.0

Источник: https://static.crates.io/crates/rust_decimal/rust_decimal-1.43.0.crate

```text
Copyright (c) 2016 Paul Mason
```

<a id="cargo-notice-281"></a>
#### N281 — rustc-hash@1.1.0, rustc-hash@2.1.2

Источник: https://static.crates.io/crates/rustc-hash/rustc-hash-1.1.0.crate, https://static.crates.io/crates/rustc-hash/rustc-hash-2.1.2.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
The Rust Project Developers
```

<a id="cargo-notice-282"></a>
#### N282 — rustix@1.1.6

Источник: https://static.crates.io/crates/rustix/rustix-1.1.6.crate

```text
Short version for non-lawyers:

`rustix` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `rustix` project are retained by their contributors.
No copyright assignment is required to contribute to the `rustix`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `rustix`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
```

<a id="cargo-notice-283"></a>
#### N283 — rustls-native-certs@0.8.3

Источник: https://static.crates.io/crates/rustls-native-certs/rustls-native-certs-0.8.3.crate

```text
Rustls is distributed under the following three licenses:

- Apache License version 2.0.
- MIT license.
- ISC license.

These are included as LICENSE-APACHE, LICENSE-MIT and LICENSE-ISC
respectively.  You may use this software under the terms of any
of these licenses, at your option.
```

<a id="cargo-notice-284"></a>
#### N284 — rustls-pki-types@1.14.1

Источник: https://static.crates.io/crates/rustls-pki-types/rustls-pki-types-1.14.1.crate

```text
Copyright 2023 Dirkjan Ochtman
```

<a id="cargo-notice-285"></a>
#### N285 — rustls-pki-types@1.14.1

Источник: https://static.crates.io/crates/rustls-pki-types/rustls-pki-types-1.14.1.crate

```text
Copyright (c) 2023 Dirkjan Ochtman <dirkjan@ochtman.nl>
```

<a id="cargo-notice-286"></a>
#### N286 — rustls-platform-verifier@0.6.2

Источник: https://static.crates.io/crates/rustls-platform-verifier/rustls-platform-verifier-0.6.2.crate

```text
Copyright (c) 2022 1Password
```

<a id="cargo-notice-287"></a>
#### N287 — rustls-webpki@0.103.13

Источник: https://static.crates.io/crates/rustls-webpki/rustls-webpki-0.103.13.crate

```text
Except as otherwise noted, this project is licensed under the following
(ISC-style) terms:

Copyright 2015 Brian Smith.
```

<a id="cargo-notice-288"></a>
#### N288 — rustybuzz@0.20.1, windows-collections@0.3.2, windows-core@0.58.0, windows-core@0.62.2, windows-future@0.3.2, windows-link@0.2.1, windows-numerics@0.3.1, windows-registry@0.6.1, windows-result@0.2.0, windows-result@0.4.1, windows-strings@0.1.0, windows-strings@0.5.1, windows-sys@0.61.2, windows-targets@0.52.6, windows-threading@0.2.1, windows@0.58.0, windows@0.62.2, windows_x86_64_msvc@0.52.6

Источник: https://static.crates.io/crates/rustybuzz/rustybuzz-0.20.1.crate, https://static.crates.io/crates/windows-collections/windows-collections-0.3.2.crate, https://static.crates.io/crates/windows-core/windows-core-0.58.0.crate, https://static.crates.io/crates/windows-core/windows-core-0.62.2.crate, https://static.crates.io/crates/windows-future/windows-future-0.3.2.crate, https://static.crates.io/crates/windows-link/windows-link-0.2.1.crate, https://static.crates.io/crates/windows-numerics/windows-numerics-0.3.1.crate, https://static.crates.io/crates/windows-registry/windows-registry-0.6.1.crate, https://static.crates.io/crates/windows-result/windows-result-0.2.0.crate, https://static.crates.io/crates/windows-result/windows-result-0.4.1.crate, https://static.crates.io/crates/windows-strings/windows-strings-0.1.0.crate, https://static.crates.io/crates/windows-strings/windows-strings-0.5.1.crate, https://static.crates.io/crates/windows-sys/windows-sys-0.61.2.crate, https://static.crates.io/crates/windows-targets/windows-targets-0.52.6.crate, https://static.crates.io/crates/windows-threading/windows-threading-0.2.1.crate, https://static.crates.io/crates/windows/windows-0.58.0.crate, https://static.crates.io/crates/windows/windows-0.62.2.crate, https://static.crates.io/crates/windows_x86_64_msvc/windows_x86_64_msvc-0.52.6.crate

```text
MIT License

    Copyright (c) Microsoft Corporation.

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE
```

<a id="cargo-notice-289"></a>
#### N289 — ryu@1.0.20

Источник: https://static.crates.io/crates/ryu/ryu-1.0.20.crate

```text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-290"></a>
#### N290 — same-file@1.0.6, winapi-util@0.1.11

Источник: https://static.crates.io/crates/same-file/same-file-1.0.6.crate, https://static.crates.io/crates/winapi-util/winapi-util-0.1.11.crate

```text
Copyright (c) 2017 Andrew Gallant
```

<a id="cargo-notice-291"></a>
#### N291 — schannel@0.1.28

Источник: https://static.crates.io/crates/schannel/schannel-0.1.28.crate

```text
Copyright (c) 2015 steffengy
```

<a id="cargo-notice-292"></a>
#### N292 — schemars@1.2.3

Источник: https://static.crates.io/crates/schemars/schemars-1.2.3.crate

```text
Copyright (c) 2019 Graham Esau
```

<a id="cargo-notice-293"></a>
#### N293 — scopeguard@1.2.0

Источник: https://static.crates.io/crates/scopeguard/scopeguard-1.2.0.crate

```text
Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers
```

<a id="cargo-notice-294"></a>
#### N294 — seahash@4.1.0

Источник: https://static.crates.io/crates/seahash/seahash-4.1.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
ticki <ticki@users.noreply.github.com>
Tom Almeida <tom@tommoa.me>
```

<a id="cargo-notice-295"></a>
#### N295 — secret-service@5.2.0

Источник: https://static.crates.io/crates/secret-service/secret-service-5.2.0.crate

```text
Copyright (c) 2025 secret-service Developers
```

<a id="cargo-notice-296"></a>
#### N296 — security-framework-sys@2.17.0, security-framework@2.11.1, security-framework@3.7.0

Источник: https://static.crates.io/crates/security-framework-sys/security-framework-sys-2.17.0.crate, https://static.crates.io/crates/security-framework/security-framework-2.11.1.crate, https://static.crates.io/crates/security-framework/security-framework-3.7.0.crate

```text
Copyright (c) 2015 Steven Fackler
```

<a id="cargo-notice-297"></a>
#### N297 — security-framework@2.11.1, security-framework@3.7.0

Источник: https://static.crates.io/crates/security-framework/security-framework-2.11.1.crate, https://static.crates.io/crates/security-framework/security-framework-3.7.0.crate

```text
This project contains documentation adapted from Apple Inc.'s Security Framework
under the following license:

APPLE PUBLIC SOURCE LICENSE
Version 2.0 -  August 6, 2003

Please read this License carefully before downloading this software.  By downloading or using this software, you are agreeing to be bound by the terms of this License.  If you do not or cannot agree to the terms of this License, please do not download or use the software.

Apple Note:  In January 2007, Apple changed its corporate name from "Apple Computer, Inc." to "Apple Inc."  This change has been reflected below and copyright years updated, but no other changes have been made to the APSL 2.0.

1.  General; Definitions.  This License applies to any program or other work which Apple Inc. ("Apple") makes publicly available and which contains a notice placed by Apple identifying such program or work as "Original Code" and stating that it is subject to the terms of this Apple Public Source License version 2.0 ("License").  As used in this License:

1.1  "Applicable Patent Rights" mean:  (a) in the case where Apple is the grantor of rights, (i) claims of patents that are now or hereafter acquired, owned by or assigned to Apple and (ii) that cover subject matter contained in the Original Code, but only to the extent necessary to use, reproduce and/or distribute the Original Code without infringement; and (b) in the case where You are the grantor of rights, (i) claims of patents that are now or hereafter acquired, owned by or assigned to You and (ii) that cover subject matter in Your Modifications, taken alone or in combination with Original Code.

1.2 "Contributor" means any person or entity that creates or contributes to the creation of Modifications.

1.3  "Covered Code" means the Original Code, Modifications, the combination of Original Code and any Modifications, and/or any respective portions thereof.

1.4 "Externally Deploy" means: (a) to sublicense, distribute or otherwise make Covered Code available, directly or indirectly, to anyone other than You; and/or (b) to use Covered Code, alone or as part of a Larger Work, in any way to provide a service, including but not limited to delivery of content, through electronic communication with a client other than You.

1.5 "Larger Work" means a work which combines Covered Code or portions thereof with code not governed by the terms of this License.

1.6 "Modifications" mean any addition to, deletion from, and/or change to, the substance and/or structure of the Original Code, any previous Modifications, the combination of Original Code and any previous Modifications, and/or any respective portions thereof.  When code is released as a series of files, a Modification is:  (a) any addition to or deletion from the contents of a file containing Covered Code; and/or (b) any new file or other representation of computer program statements that contains any part of Covered Code. 

1.7 "Original Code" means (a) the Source Code of a program or other work as originally made available by Apple under this License, including the Source Code of any updates or upgrades to such programs or works made available by Apple under this License, and that has been expressly identified by Apple as such in the header file(s) of such work; and (b) the object code compiled from such Source Code and originally made available by Apple under this License

1.8 "Source Code" means the human readable form of a program or other work that is suitable for making modifications to it, including all modules it contains, plus any associated interface definition files, scripts used to control compilation and installation of an executable (object code).

1.9 "You" or "Your" means an individual or a legal entity exercising rights under this License.  For legal entities, "You" or "Your" includes any entity which controls, is controlled by, or is under common control with, You, where "control" means (a) the power, direct or indirect, to cause the direction or management of such entity, whether by contract or otherwise, or (b) ownership of fifty percent (50%) or more of the outstanding shares or beneficial ownership of such entity.

2.  Permitted Uses; Conditions & Restrictions.   Subject to the terms and conditions of this License, Apple hereby grants You, effective on the date You accept this License and download the Original Code, a world-wide, royalty-free, non-exclusive license, to the extent of Apple's Applicable Patent Rights and copyrights covering the Original Code, to do the following:

2.1 Unmodified Code.  You may use, reproduce, display, perform, internally distribute within Your organization, and Externally Deploy verbatim, unmodified copies of the Original Code, for commercial or non-commercial purposes, provided that in each instance:

(a) You must retain and reproduce in all copies of Original Code the copyright and other proprietary notices and disclaimers of Apple as they appear in the Original Code, and keep intact all notices in the Original Code that refer to this License; and

(b)     You must include a copy of this License with every copy of Source Code of Covered Code and documentation You distribute or Externally Deploy, and You may not offer or impose any terms on such Source Code that alter or restrict this License or the recipients' rights hereunder, except as permitted under Section 6.

2.2 Modified Code.  You may modify Covered Code and use, reproduce, display, perform, internally distribute within Your organization, and Externally Deploy Your Modifications and Covered Code, for commercial or non-commercial purposes, provided that in each instance You also meet all of these conditions:

(a) You must satisfy all the conditions of Section 2.1 with respect to the Source Code of the Covered Code; 

(b) You must duplicate, to the extent it does not already exist, the notice in Exhibit A in each file of the Source Code of all Your Modifications, and cause the modified files to carry prominent notices stating that You changed the files and the date of any change; and

(c) If You Externally Deploy Your Modifications, You must make Source Code of all Your Externally Deployed Modifications either available to those to whom You have Externally Deployed Your Modifications, or publicly available.  Source Code of Your Externally Deployed Modifications must be released under the terms set forth in this License, including the license grants set forth in Section 3 below, for as long as you Externally Deploy the Covered Code or twelve (12) months from the date of initial External Deployment, whichever is longer. You should preferably distribute the Source Code of Your Externally Deployed Modifications electronically (e.g. download from a web site).

2.3 Distribution of Executable Versions.  In addition, if You Externally Deploy Covered Code (Original Code and/or Modifications) in object code, executable form only, You must include a prominent notice, in the code itself as well as in related documentation, stating that Source Code of the Covered Code is available under the terms of this License with information on how and where to obtain such Source Code.  

2.4 Third Party Rights.  You expressly acknowledge and agree that although Apple and each Contributor grants the licenses to their respective portions of the Covered Code set forth herein, no assurances are provided by Apple or any Contributor that the Covered Code does not infringe the patent or other intellectual property rights of any other entity. Apple and each Contributor disclaim any liability to You for claims brought by any other entity based on infringement of intellectual property rights or otherwise. As a condition to exercising the rights and licenses granted hereunder, You hereby assume sole responsibility to secure any other intellectual property rights needed, if any. For example, if a third party patent license is required to allow You to distribute the Covered Code, it is Your responsibility to acquire that license before distributing the Covered Code.

3.  Your Grants.  In consideration of, and as a condition to, the licenses granted to You under this License, You hereby grant to any person or entity receiving or distributing Covered Code under this License a non-exclusive, royalty-free, perpetual, irrevocable license, under Your Applicable Patent Rights and other intellectual property rights (other than patent) owned or controlled by You, to use, reproduce, display, perform, modify, sublicense, distribute and Externally Deploy Your Modifications of the same scope and extent as Apple's licenses under Sections 2.1 and 2.2 above.  

4.  Larger Works.  You may create a Larger Work by combining Covered Code with other code not governed by the terms of this License and distribute the Larger Work as a single product.  In each such instance, You must make sure the requirements of this License are fulfilled for the Covered Code or any portion thereof. 

5.  Limitations on Patent License.   Except as expressly stated in Section 2, no other patent rights, express or implied, are granted by Apple herein.  Modifications and/or Larger Works may require additional patent licenses from Apple which Apple may grant in its sole discretion.  

6.  Additional Terms.  You may choose to offer, and to charge a fee for, warranty, support, indemnity or liability obligations and/or other rights consistent with the scope of the license granted herein ("Additional Terms") to one or more recipients of Covered Code. However, You may do so only on Your own behalf and as Your sole responsibility, and not on behalf of Apple or any Contributor. You must obtain the recipient's agreement that any such Additional Terms are offered by You alone, and You hereby agree to indemnify, defend and hold Apple and every Contributor harmless for any liability incurred by or claims asserted against Apple or such Contributor by reason of any such Additional Terms. 

7.  Versions of the License.  Apple may publish revised and/or new versions of this License from time to time.  Each version will be given a distinguishing version number.  Once Original Code has been published under a particular version of this License, You may continue to use it under the terms of that version. You may also choose to use such Original Code under the terms of any subsequent version of this License published by Apple.  No one other than Apple has the right to modify the terms applicable to Covered Code created under this License.  

8.  NO WARRANTY OR SUPPORT.  The Covered Code may contain in whole or in part pre-release, untested, or not fully tested works.  The Covered Code may contain errors that could cause failures or loss of data, and may be incomplete or contain inaccuracies.  You expressly acknowledge and agree that use of the Covered Code, or any portion thereof, is at Your sole and entire risk.  THE COVERED CODE IS PROVIDED "AS IS" AND WITHOUT WARRANTY, UPGRADES OR SUPPORT OF ANY KIND AND APPLE AND APPLE'S LICENSOR(S) (COLLECTIVELY REFERRED TO AS "APPLE" FOR THE PURPOSES OF SECTIONS 8 AND 9) AND ALL CONTRIBUTORS EXPRESSLY DISCLAIM ALL WARRANTIES AND/OR CONDITIONS, EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES AND/OR CONDITIONS OF MERCHANTABILITY, OF SATISFACTORY QUALITY, OF FITNESS FOR A PARTICULAR PURPOSE, OF ACCURACY, OF QUIET ENJOYMENT, AND NONINFRINGEMENT OF THIRD PARTY RIGHTS.  APPLE AND EACH CONTRIBUTOR DOES NOT WARRANT AGAINST INTERFERENCE WITH YOUR ENJOYMENT OF THE COVERED CODE, THAT THE FUNCTIONS CONTAINED IN THE COVERED CODE WILL MEET YOUR REQUIREMENTS, THAT THE OPERATION OF THE COVERED CODE WILL BE UNINTERRUPTED OR ERROR-FREE, OR THAT DEFECTS IN THE COVERED CODE WILL BE CORRECTED.  NO ORAL OR WRITTEN INFORMATION OR ADVICE GIVEN BY APPLE, AN APPLE AUTHORIZED REPRESENTATIVE OR ANY CONTRIBUTOR SHALL CREATE A WARRANTY.  You acknowledge that the Covered Code is not intended for use in the operation of nuclear facilities, aircraft navigation, communication systems, or air traffic control machines in which case the failure of the Covered Code could lead to death, personal injury, or severe physical or environmental damage.

9.  LIMITATION OF LIABILITY. TO THE EXTENT NOT PROHIBITED BY LAW, IN NO EVENT SHALL APPLE OR ANY CONTRIBUTOR BE LIABLE FOR ANY INCIDENTAL, SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES ARISING OUT OF OR RELATING TO THIS LICENSE OR YOUR USE OR INABILITY TO USE THE COVERED CODE, OR ANY PORTION THEREOF, WHETHER UNDER A THEORY OF CONTRACT, WARRANTY, TORT (INCLUDING NEGLIGENCE), PRODUCTS LIABILITY OR OTHERWISE, EVEN IF APPLE OR SUCH CONTRIBUTOR HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES AND NOTWITHSTANDING THE FAILURE OF ESSENTIAL PURPOSE OF ANY REMEDY. SOME JURISDICTIONS DO NOT ALLOW THE LIMITATION OF LIABILITY OF INCIDENTAL OR CONSEQUENTIAL DAMAGES, SO THIS LIMITATION MAY NOT APPLY TO YOU. In no event shall Apple's total liability to You for all damages (other than as may be required by applicable law) under this License exceed the amount of fifty dollars ($50.00).

10. Trademarks.  This License does not grant any rights to use the trademarks or trade names  "Apple", "Mac", "Mac OS", "QuickTime", "QuickTime Streaming Server" or any other trademarks, service marks, logos or trade names belonging to Apple (collectively "Apple Marks") or to any trademark, service mark, logo or trade name belonging to any Contributor.  You agree not to use any Apple Marks in or as part of the name of products derived from the Original Code or to endorse or promote products derived from the Original Code other than as expressly permitted by and in strict compliance at all times with Apple's third party trademark usage guidelines which are posted at http://www.apple.com/legal/guidelinesfor3rdparties.html.  

11. Ownership. Subject to the licenses granted under this License, each Contributor retains all rights, title and interest in and to any Modifications made by such Contributor.  Apple retains all rights, title and interest in and to the Original Code and any Modifications made by or on behalf of Apple ("Apple Modifications"), and such Apple Modifications will not be automatically subject to this License.  Apple may, at its sole discretion, choose to license such Apple Modifications under this License, or on different terms from those contained in this License or may choose not to license them at all.  

12. Termination.  

12.1    Termination.  This License and the rights granted hereunder will terminate:

(a) automatically without notice from Apple if You fail to comply with any term(s) of this License and fail to cure such breach within 30 days of becoming aware of such breach;
(b) immediately in the event of the circumstances described in Section 13.5(b); or
(c) automatically without notice from Apple if You, at any time during the term of this License, commence an action for patent infringement against Apple; provided that Apple did not first commence an action for patent infringement against You in that instance.

12.2    Effect of Termination.  Upon termination, You agree to immediately stop any further use, reproduction, modification, sublicensing and distribution of the Covered Code.  All sublicenses to the Covered Code which have been properly granted prior to termination shall survive any termination of this License.  Provisions which, by their nature, should remain in effect beyond the termination of this License shall survive, including but not limited to Sections 3, 5, 8, 9, 10, 11, 12.2 and 13.  No party will be liable to any other for compensation, indemnity or damages of any sort solely as a result of terminating this License in accordance with its terms, and termination of this License will be without prejudice to any other right or remedy of any party.

13.     Miscellaneous.

13.1    Government End Users.   The Covered Code is a "commercial item" as defined in FAR 2.101.  Government software and technical data rights in the Covered Code include only those rights customarily provided to the public as defined in this License. This customary commercial license in technical data and software is provided in accordance with FAR 12.211 (Technical Data) and 12.212 (Computer Software) and, for Department of Defense purchases, DFAR 252.227-7015 (Technical Data -- Commercial Items) and 227.7202-3 (Rights in Commercial Computer Software or Computer Software Documentation).  Accordingly, all U.S. Government End Users acquire Covered Code with only those rights set forth herein.

13.2    Relationship of Parties.  This License will not be construed as creating an agency, partnership, joint venture or any other form of legal association between or among You, Apple or any Contributor, and You will not represent to the contrary, whether expressly, by implication, appearance or otherwise.

13.3    Independent Development.   Nothing in this License will impair Apple's right to acquire, license, develop, have others develop for it, market and/or distribute technology or products that perform the same or similar functions as, or otherwise compete with, Modifications, Larger Works, technology or products that You may develop, produce, market or distribute.

13.4    Waiver; Construction.  Failure by Apple or any Contributor to enforce any provision of this License will not be deemed a waiver of future enforcement of that or any other provision.  Any law or regulation which provides that the language of a contract shall be construed against the drafter will not apply to this License.

13.5    Severability.  (a) If for any reason a court of competent jurisdiction finds any provision of this License, or portion thereof, to be unenforceable, that provision of the License will be enforced to the maximum extent permissible so as to effect the economic benefits and intent of the parties, and the remainder of this License will continue in full force and effect.  (b) Notwithstanding the foregoing, if applicable law prohibits or restricts You from fully and/or specifically complying with Sections 2 and/or 3 or prevents the enforceability of either of those Sections, this License will immediately terminate and You must immediately discontinue any use of the Covered Code and destroy all copies of it that are in your possession or control.

13.6    Dispute Resolution.  Any litigation or other dispute resolution between You and Apple relating to this License shall take place in the Northern District of California, and You and Apple hereby consent to the personal jurisdiction of, and venue in, the state and federal courts within that District with respect to this License. The application of the United Nations Convention on Contracts for the International Sale of Goods is expressly excluded.

13.7    Entire Agreement; Governing Law.  This License constitutes the entire agreement between the parties with respect to the subject matter hereof.  This License shall be governed by the laws of the United States and the State of California, except that body of California law concerning conflicts of law. 

Where You are located in the province of Quebec, Canada, the following clause applies:  The parties hereby confirm that they have requested that this License and all related documents be drafted in English.  Les parties ont exigé que le présent contrat et tous les documents connexes soient rédigés en anglais.

EXHIBIT A. 

"Portions Copyright (c) 1999-2007 Apple Inc.  All Rights Reserved.

This file contains Original Code and/or Modifications of Original Code as defined in and that are subject to the Apple Public Source License Version 2.0 (the 'License').  You may not use this file except in compliance with the License.  Please obtain a copy of the License at http://www.opensource.apple.com/apsl/ and read it before using this file.

The Original Code and all software distributed under the License are distributed on an 'AS IS' basis, WITHOUT WARRANTY OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND APPLE HEREBY DISCLAIMS ALL SUCH WARRANTIES, INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, QUIET ENJOYMENT OR NON-INFRINGEMENT.  Please see the License for the specific language governing rights and limitations under the License."
```

<a id="cargo-notice-298"></a>
#### N298 — serde@1.0.229, serde_core@1.0.229

Источник: https://static.crates.io/crates/serde/serde-1.0.229.crate, https://static.crates.io/crates/serde_core/serde_core-1.0.229.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Erick Tryzelaar <erick.tryzelaar@gmail.com>
David Tolnay <dtolnay@gmail.com>
```

<a id="cargo-notice-299"></a>
#### N299 — serde_spanned@1.1.3, toml@1.2.1+spec-1.1.0, toml_datetime@1.1.3+spec-1.1.0, toml_parser@1.1.5+spec-1.1.0, toml_writer@1.2.0+spec-1.1.0

Источник: https://static.crates.io/crates/serde_spanned/serde_spanned-1.1.3.crate, https://static.crates.io/crates/toml/toml-1.2.1%2Bspec-1.1.0.crate, https://static.crates.io/crates/toml_datetime/toml_datetime-1.1.3%2Bspec-1.1.0.crate, https://static.crates.io/crates/toml_parser/toml_parser-1.1.5%2Bspec-1.1.0.crate, https://static.crates.io/crates/toml_writer/toml_writer-1.2.0%2Bspec-1.1.0.crate

```text
Copyright (c) Individual contributors
```

<a id="cargo-notice-300"></a>
#### N300 — serde_urlencoded@0.7.1

Источник: https://static.crates.io/crates/serde_urlencoded/serde_urlencoded-0.7.1.crate

```text
Copyright (c) 2016 Anthony Ramine
```

<a id="cargo-notice-301"></a>
#### N301 — sha1@0.11.0, sha2@0.11.0

Источник: https://static.crates.io/crates/sha1/sha1-0.11.0.crate, https://static.crates.io/crates/sha2/sha2-0.11.0.crate

```text
Copyright (c) 2016-2026 The RustCrypto Project Developers
Copyright (c) 2016 Artyom Pavlov
Copyright (c) 2009-2013 Mozilla Foundation
Copyright (c) 2006-2009 Graydon Hoare
```

<a id="cargo-notice-302"></a>
#### N302 — sha1_smol@1.0.1

Источник: https://static.crates.io/crates/sha1_smol/sha1_smol-1.0.1.crate

```text
- Armin Ronacher
- Koka El Kiwi
```

<a id="cargo-notice-303"></a>
#### N303 — sha1_smol@1.0.1

Источник: https://static.crates.io/crates/sha1_smol/sha1_smol-1.0.1.crate

```text
BSD 3-Clause License

Copyright (c) 2018, the respective contributors, as shown by the AUTHORS file.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

* Neither the name of the copyright holder nor the names of its
  contributors may be used to endorse or promote products derived from
  this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

-----

src/simd.rs is licensed under the MIT license:

Copyright (c) 2006-2009 Graydon Hoare
Copyright (c) 2009-2013 Mozilla Foundation
```

<a id="cargo-notice-304"></a>
#### N304 — signal-hook-registry@1.4.7

Источник: https://static.crates.io/crates/signal-hook-registry/signal-hook-registry-1.4.7.crate

```text
Copyright (c) 2017 tokio-jsonrpc developers
```

<a id="cargo-notice-305"></a>
#### N305 — simd-adler32@0.3.10

Источник: https://static.crates.io/crates/simd-adler32/simd-adler32-0.3.10.crate

```text
Copyright (c) [2021] [Marvin Countryman]
```

<a id="cargo-notice-306"></a>
#### N306 — simplecss@0.2.2

Источник: https://static.crates.io/crates/simplecss/simplecss-0.2.2.crate

```text
# This is the list of SimpleCSS's significant contributors.
#
# This does not necessarily list everyone who has contributed code,
# especially since many employees of one corporation may be contributing.
# To see the full list of contributors, see the revision history in
# source control.
Yevhenii Reizner
```

<a id="cargo-notice-307"></a>
#### N307 — simplecss@0.2.2, unicode-vo@0.1.0

Источник: https://static.crates.io/crates/simplecss/simplecss-0.2.2.crate, https://static.crates.io/crates/unicode-vo/unicode-vo-0.1.0.crate

```text
Copyright (c) 2018 Reizner Evgeniy
```

<a id="cargo-notice-308"></a>
#### N308 — siphasher@1.0.1

Источник: https://raw.githubusercontent.com/jedisct1/rust-siphash/f57236be563e74ed9d4a3df93b6d2da15660bd18/COPYING, https://static.crates.io/crates/siphasher/siphasher-1.0.1.crate

```text
Copyright 2012-2016 The Rust Project Developers.
Copyright 2016-2024 Frank Denis.

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option.
```

<a id="cargo-notice-309"></a>
#### N309 — slab@0.4.11

Источник: https://static.crates.io/crates/slab/slab-0.4.11.crate

```text
Copyright (c) 2019 Carl Lerche
```

<a id="cargo-notice-310"></a>
#### N310 — slotmap@1.1.1

Источник: https://static.crates.io/crates/slotmap/slotmap-1.1.1.crate

```text
Copyright (c) 2021 Orson Peters <orsonpeters@gmail.com>
```

<a id="cargo-notice-311"></a>
#### N311 — smallvec@1.16.4

Источник: https://static.crates.io/crates/smallvec/smallvec-1.16.4.crate

```text
Copyright (c) 2018 The Servo Project Developers
```

<a id="cargo-notice-312"></a>
#### N312 — smol_str@0.3.7

Источник: https://static.crates.io/crates/smol_str/smol_str-0.3.7.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Aleksey Kladov <aleksey.kladov@gmail.com>
Lukas Wirth <lukastw97@gmail.com>
```

<a id="cargo-notice-313"></a>
#### N313 — spin@0.10.1, spin@0.9.8, tracing-core@0.1.36, zip@9.8.2

Источник: https://static.crates.io/crates/spin/spin-0.10.1.crate, https://static.crates.io/crates/spin/spin-0.9.8.crate, https://static.crates.io/crates/tracing-core/tracing-core-0.1.36.crate, https://static.crates.io/crates/zip/zip-9.8.2.crate

```text
Copyright (c) 2014 Mathijs van de Nes
```

<a id="cargo-notice-314"></a>
#### N314 — sqlx-core@0.9.1, sqlx-sqlite@0.9.1, sqlx@0.9.1

Источник: https://static.crates.io/crates/sqlx-core/sqlx-core-0.9.1.crate, https://static.crates.io/crates/sqlx-sqlite/sqlx-sqlite-0.9.1.crate, https://static.crates.io/crates/sqlx/sqlx-0.9.1.crate

```text
Copyright (C) SQLx Contributors
Portions of this work Copyright (C) LaunchBadge, LLC
```

<a id="cargo-notice-315"></a>
#### N315 — stable_deref_trait@1.2.1

Источник: https://static.crates.io/crates/stable_deref_trait/stable_deref_trait-1.2.1.crate

```text
Copyright (c) 2017 Robert Grosse
```

<a id="cargo-notice-316"></a>
#### N316 — static_assertions@1.1.0

Источник: https://static.crates.io/crates/static_assertions/static_assertions-1.1.0.crate

```text
Copyright (c) 2017 Nikolai Vazquez
```

<a id="cargo-notice-317"></a>
#### N317 — str_indices@0.4.4

Источник: https://static.crates.io/crates/str_indices/str_indices-0.4.4.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Nathan Vegdahl <cessen@cessen.com>
```

<a id="cargo-notice-318"></a>
#### N318 — strict-num@0.1.1

Источник: https://static.crates.io/crates/strict-num/strict-num-0.1.1.crate

```text
Copyright (c) 2022 Yevhenii Reizner
```

<a id="cargo-notice-319"></a>
#### N319 — strum@0.28.0

Источник: https://static.crates.io/crates/strum/strum-0.28.0.crate

```text
Copyright (c) 2019 Peter Glotfelty
```

<a id="cargo-notice-320"></a>
#### N320 — subtle@2.6.1

Источник: https://static.crates.io/crates/subtle/subtle-2.6.1.crate

```text
Copyright (c) 2016-2017 Isis Agora Lovecruft, Henry de Valence. All rights reserved.
Copyright (c) 2016-2024 Isis Agora Lovecruft. All rights reserved.
```

<a id="cargo-notice-321"></a>
#### N321 — svg_fmt@0.4.5

Источник: https://raw.githubusercontent.com/nical/rust_debug/93f414cd572b5c2781df93dbdc068ed13443d05a/LICENSE

```text
Copyright (c) 2019 Nicolas Silva
```

<a id="cargo-notice-322"></a>
#### N322 — svgtypes@0.15.3, svgtypes@0.16.1

Источник: https://static.crates.io/crates/svgtypes/svgtypes-0.15.3.crate, https://static.crates.io/crates/svgtypes/svgtypes-0.16.1.crate

```text
# This is the list of svgtypes' significant contributors.
#
# This does not necessarily list everyone who has contributed code,
# especially since many employees of one corporation may be contributing.
# To see the full list of contributors, see the revision history in
# source control.
Yevhenii Reizner
```

<a id="cargo-notice-323"></a>
#### N323 — swash@0.2.10, yazi@0.2.1, zeno@0.3.3

Источник: https://static.crates.io/crates/swash/swash-0.2.10.crate, https://static.crates.io/crates/yazi/yazi-0.2.1.crate, https://static.crates.io/crates/zeno/zeno-0.3.3.crate

```text
Copyright (c) 2020 Chad Brokaw
```

<a id="cargo-notice-324"></a>
#### N324 — symlink@0.1.0

Источник: https://static.crates.io/crates/symlink/symlink-0.1.0.crate

```text
This project is dual-licensed under the terms of the MIT and Apache (version 2.0) licenses.

Copyright (c) 2014 Chris Morgan and the Teepee project developers
```

<a id="cargo-notice-325"></a>
#### N325 — symlink@0.1.0

Источник: https://static.crates.io/crates/symlink/symlink-0.1.0.crate

```text
Copyright (c) 2014 Chris Morgan and the Teepee project developers
```

<a id="cargo-notice-326"></a>
#### N326 — sys-locale@0.3.2

Источник: https://static.crates.io/crates/sys-locale/sys-locale-0.3.2.crate

```text
Copyright (c) 2021 1Password
```

<a id="cargo-notice-327"></a>
#### N327 — system-configuration-sys@0.6.0, system-configuration@0.6.1

Источник: https://static.crates.io/crates/system-configuration-sys/system-configuration-sys-0.6.0.crate, https://static.crates.io/crates/system-configuration/system-configuration-0.6.1.crate

```text
Copyright (c) 2024 Mullvad VPN AB
```

<a id="cargo-notice-328"></a>
#### N328 — taffy@0.15.1

Источник: https://raw.githubusercontent.com/DioxusLabs/taffy/0064bd54cbe38bf1d8bcd6ec6ab0704d45fb048a/LICENSE

```text
Copyright (c) 2018 Visly Inc.
Copyright (c) 2026 Taffy Authors
```

<a id="cargo-notice-329"></a>
#### N329 — tempfile@3.27.0

Источник: https://static.crates.io/crates/tempfile/tempfile-3.27.0.crate

```text
Copyright (c) 2015 Steven Allen
```

<a id="cargo-notice-330"></a>
#### N330 — tiff@0.11.3

Источник: https://static.crates.io/crates/tiff/tiff-0.11.3.crate

```text
Copyright (c) 2018 PistonDevelopers
```

<a id="cargo-notice-331"></a>
#### N331 — time-core@0.1.6, time@0.3.44

Источник: https://static.crates.io/crates/time-core/time-core-0.1.6.crate, https://static.crates.io/crates/time/time-0.3.44.crate

```text
Copyright (c) Jacob Pratt et al.
```

<a id="cargo-notice-332"></a>
#### N332 — tiny-skia-path@0.11.4, tiny-skia@0.11.4

Источник: https://static.crates.io/crates/tiny-skia-path/tiny-skia-path-0.11.4.crate, https://static.crates.io/crates/tiny-skia/tiny-skia-0.11.4.crate

```text
Copyright (c) 2011 Google Inc. All rights reserved.
Copyright (c) 2020 Yevhenii Reizner All rights reserved.
```

<a id="cargo-notice-333"></a>
#### N333 — tinyvec_macros@0.1.1

Источник: https://static.crates.io/crates/tinyvec_macros/tinyvec_macros-0.1.1.crate

```text
Copyright 2020 Tomasz "Soveu" Marx
```

<a id="cargo-notice-334"></a>
#### N334 — tinyvec_macros@0.1.1

Источник: https://static.crates.io/crates/tinyvec_macros/tinyvec_macros-0.1.1.crate

```text
Copyright (c) 2020 Soveu
```

<a id="cargo-notice-335"></a>
#### N335 — tokio-stream@0.1.19, tokio-util@0.7.18, tokio@1.54.1

Источник: https://static.crates.io/crates/tokio-stream/tokio-stream-0.1.19.crate, https://static.crates.io/crates/tokio-util/tokio-util-0.7.18.crate, https://static.crates.io/crates/tokio/tokio-1.54.1.crate

```text
Copyright (c) Tokio Contributors
```

<a id="cargo-notice-336"></a>
#### N336 — tokio-native-tls@0.3.1, tracing-appender@0.2.5, tracing-core@0.1.36, tracing-log@0.2.0, tracing-subscriber@0.3.23, tracing@0.1.44

Источник: https://static.crates.io/crates/tokio-native-tls/tokio-native-tls-0.3.1.crate, https://static.crates.io/crates/tracing-appender/tracing-appender-0.2.5.crate, https://static.crates.io/crates/tracing-core/tracing-core-0.1.36.crate, https://static.crates.io/crates/tracing-log/tracing-log-0.2.0.crate, https://static.crates.io/crates/tracing-subscriber/tracing-subscriber-0.3.23.crate, https://static.crates.io/crates/tracing/tracing-0.1.44.crate

```text
Copyright (c) 2019 Tokio Contributors
```

<a id="cargo-notice-337"></a>
#### N337 — tokio-rustls@0.26.4

Источник: https://static.crates.io/crates/tokio-rustls/tokio-rustls-0.26.4.crate

```text
Copyright 2017 quininer kel
```

<a id="cargo-notice-338"></a>
#### N338 — tokio-rustls@0.26.4

Источник: https://static.crates.io/crates/tokio-rustls/tokio-rustls-0.26.4.crate

```text
Copyright (c) 2017 quininer kel
```

<a id="cargo-notice-339"></a>
#### N339 — tokio-tungstenite@0.30.0

Источник: https://static.crates.io/crates/tokio-tungstenite/tokio-tungstenite-0.30.0.crate

```text
Copyright (c) 2017 Daniel Abramov
Copyright (c) 2017 Alexey Galakhov
```

<a id="cargo-notice-340"></a>
#### N340 — tonic-prost@0.14.9, tonic@0.14.9

Источник: https://raw.githubusercontent.com/grpc/grpc-rust/4c0f455c264fe2ec9f9ab5d0cc7fd2824d5daf70/LICENSE, https://static.crates.io/crates/tonic/tonic-0.14.9.crate

```text
Copyright 2019 gRPC authors.
```

<a id="cargo-notice-341"></a>
#### N341 — tower-layer@0.3.3, tower-service@0.3.3, tower@0.5.3

Источник: https://static.crates.io/crates/tower-layer/tower-layer-0.3.3.crate, https://static.crates.io/crates/tower-service/tower-service-0.3.3.crate, https://static.crates.io/crates/tower/tower-0.5.3.crate

```text
Copyright (c) 2019 Tower Contributors
```

<a id="cargo-notice-342"></a>
#### N342 — tower-http@0.6.8

Источник: https://static.crates.io/crates/tower-http/tower-http-0.6.8.crate

```text
Copyright (c) 2019-2021 Tower Contributors
```

<a id="cargo-notice-343"></a>
#### N343 — triomphe@0.1.17, unicode-script@0.5.8

Источник: https://static.crates.io/crates/triomphe/triomphe-0.1.17.crate, https://static.crates.io/crates/unicode-script/unicode-script-0.5.8.crate

```text
Copyright (c) 2019 Manish Goregaokar
```

<a id="cargo-notice-344"></a>
#### N344 — try-lock@0.2.5

Источник: https://static.crates.io/crates/try-lock/try-lock-0.2.5.crate

```text
Copyright (c) 2018-2023 Sean McArthur
Copyright (c) 2016 Alex Crichton
```

<a id="cargo-notice-345"></a>
#### N345 — tungstenite@0.30.0

Источник: https://static.crates.io/crates/tungstenite/tungstenite-0.30.0.crate

```text
Copyright (c) 2017 Alexey Galakhov
Copyright (c) 2016 Jason Housley
```

<a id="cargo-notice-346"></a>
#### N346 — typed-path@0.13.0

Источник: https://static.crates.io/crates/typed-path/typed-path-0.13.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Chip Senkbeil <chip@senkbeil.org>
```

<a id="cargo-notice-347"></a>
#### N347 — typenum@1.19.0

Источник: https://static.crates.io/crates/typenum/typenum-1.19.0.crate

```text
MIT OR Apache-2.0
```

<a id="cargo-notice-348"></a>
#### N348 — typenum@1.19.0

Источник: https://static.crates.io/crates/typenum/typenum-1.19.0.crate

```text
Copyright 2014 Paho Lurie-Gregg
```

<a id="cargo-notice-349"></a>
#### N349 — typenum@1.19.0

Источник: https://static.crates.io/crates/typenum/typenum-1.19.0.crate

```text
Copyright (c) 2014 Paho Lurie-Gregg
```

<a id="cargo-notice-350"></a>
#### N350 — unicode-bidi@0.3.18

Источник: https://static.crates.io/crates/unicode-bidi/unicode-bidi-0.3.18.crate

```text
This software was written by the following people:

Matt Brubeck <mbrubeck@limpet.net>
Behnam Esfahbod <behnam@zwnj.org>
```

<a id="cargo-notice-351"></a>
#### N351 — unicode-bidi@0.3.18

Источник: https://static.crates.io/crates/unicode-bidi/unicode-bidi-0.3.18.crate

```text
This project is copyright 2015, The Servo Project Developers (given in the
file AUTHORS).

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
http://opensource.org/licenses/MIT>, at your option. All files in the project
carrying such notice may not be copied, modified, or distributed except
according to those terms.
```

<a id="cargo-notice-352"></a>
#### N352 — unicode-ident@1.0.22

Источник: https://static.crates.io/crates/unicode-ident/unicode-ident-1.0.22.crate

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

<a id="cargo-notice-353"></a>
#### N353 — unicode-script@0.5.8

Источник: https://static.crates.io/crates/unicode-script/unicode-script-0.5.8.crate

```text
Copyright 2021 The Unicode-rs Developers
```

<a id="cargo-notice-354"></a>
#### N354 — untrusted@0.9.0

Источник: https://static.crates.io/crates/untrusted/untrusted-0.9.0.crate

```text
// Copyright 2015-2016 Brian Smith.
//
//
```

<a id="cargo-notice-355"></a>
#### N355 — utf-8@0.7.6

Источник: https://static.crates.io/crates/utf-8/utf-8-0.7.6.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Simon Sapin <simon.sapin@exyr.org>
```

<a id="cargo-notice-356"></a>
#### N356 — utf8_iter@1.0.4

Источник: https://static.crates.io/crates/utf8_iter/utf8_iter-1.0.4.crate

```text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).

--

The implementation for Utf8CharIndices was adapted from the
CharIndices implementation of the Rust standard library at revision
ab32548539ec38a939c1b58599249f3b54130026
(https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/library/core/src/str/iter.rs).

Excerpt from https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/COPYRIGHT ,
which refers to
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-APACHE
and
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-MIT
:

For full authorship information, see the version control history or
https://thanks.rust-lang.org

Except as otherwise noted (below and/or in individual files), Rust is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
```

<a id="cargo-notice-357"></a>
#### N357 — uuid@1.29.3

Источник: https://static.crates.io/crates/uuid/uuid-1.29.3.crate

```text
Copyright (c) 2014 The Rust Project Developers
Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon
```

<a id="cargo-notice-358"></a>
#### N358 — want@0.3.2

Источник: https://static.crates.io/crates/want/want-0.3.2.crate

```text
Copyright (c) 2018-2019 Sean McArthur
```

<a id="cargo-notice-359"></a>
#### N359 — wayland-backend@0.3.17, wayland-client@0.31.15, wayland-cursor@0.31.14, wayland-protocols-plasma@0.3.12, wayland-protocols-wlr@0.3.12, wayland-protocols@0.32.13, wayland-sys@0.31.11

Источник: https://static.crates.io/crates/wayland-backend/wayland-backend-0.3.17.crate, https://static.crates.io/crates/wayland-client/wayland-client-0.31.15.crate, https://static.crates.io/crates/wayland-cursor/wayland-cursor-0.31.14.crate, https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate, https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate, https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate, https://static.crates.io/crates/wayland-sys/wayland-sys-0.31.11.crate

```text
Copyright (c) 2015 Elinor Berger
```

<a id="cargo-notice-360"></a>
#### N360 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2008-2013 Kristian Høgsberg
Copyright © 2010-2013 Intel Corporation
Copyright © 2013      Rafael Antognolli
Copyright © 2013      Jasper St. Pierre
Copyright © 2014      Jonas Ådahl
Copyright © 2014      Jason Ekstrand
Copyright © 2014-2015 Collabora, Ltd.
Copyright © 2015      Red Hat Inc.

Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next
paragraph) shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

---

The above is the version of the MIT "Expat" License used by X.org:

    http://cgit.freedesktop.org/xorg/xserver/tree/COPYING
```

<a id="cargo-notice-361"></a>
#### N361 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
GNU LESSER GENERAL PUBLIC LICENSE
                       Version 2.1, February 1999

 Copyright (C) 1991, 1999 Free Software Foundation, Inc.
	51 Franklin St, Fifth Floor, Boston, MA  02110-1301  USA
 Everyone is permitted to copy and distribute verbatim copies
 of this license document, but changing it is not allowed.

[This is the first released version of the Lesser GPL.  It also counts
 as the successor of the GNU Library Public License, version 2, hence
 the version number 2.1.]

                            Preamble

  The licenses for most software are designed to take away your
freedom to share and change it.  By contrast, the GNU General Public
Licenses are intended to guarantee your freedom to share and change
free software--to make sure the software is free for all its users.

  This license, the Lesser General Public License, applies to some
specially designated software packages--typically libraries--of the
Free Software Foundation and other authors who decide to use it.  You
can use it too, but we suggest you first think carefully about whether
this license or the ordinary General Public License is the better
strategy to use in any particular case, based on the explanations
below.

  When we speak of free software, we are referring to freedom of use,
not price.  Our General Public Licenses are designed to make sure that
you have the freedom to distribute copies of free software (and charge
for this service if you wish); that you receive source code or can get
it if you want it; that you can change the software and use pieces of
it in new free programs; and that you are informed that you can do
these things.

  To protect your rights, we need to make restrictions that forbid
distributors to deny you these rights or to ask you to surrender these
rights.  These restrictions translate to certain responsibilities for
you if you distribute copies of the library or if you modify it.

  For example, if you distribute copies of the library, whether gratis
or for a fee, you must give the recipients all the rights that we gave
you.  You must make sure that they, too, receive or can get the source
code.  If you link other code with the library, you must provide
complete object files to the recipients, so that they can relink them
with the library after making changes to the library and recompiling
it.  And you must show them these terms so they know their rights.

  We protect your rights with a two-step method: (1) we copyright the
library, and (2) we offer you this license, which gives you legal
permission to copy, distribute and/or modify the library.

  To protect each distributor, we want to make it very clear that
there is no warranty for the free library.  Also, if the library is
modified by someone else and passed on, the recipients should know
that what they have is not the original version, so that the original
author's reputation will not be affected by problems that might be
introduced by others.

  Finally, software patents pose a constant threat to the existence of
any free program.  We wish to make sure that a company cannot
effectively restrict the users of a free program by obtaining a
restrictive license from a patent holder.  Therefore, we insist that
any patent license obtained for a version of the library must be
consistent with the full freedom of use specified in this license.

  Most GNU software, including some libraries, is covered by the
ordinary GNU General Public License.  This license, the GNU Lesser
General Public License, applies to certain designated libraries, and
is quite different from the ordinary General Public License.  We use
this license for certain libraries in order to permit linking those
libraries into non-free programs.

  When a program is linked with a library, whether statically or using
a shared library, the combination of the two is legally speaking a
combined work, a derivative of the original library.  The ordinary
General Public License therefore permits such linking only if the
entire combination fits its criteria of freedom.  The Lesser General
Public License permits more lax criteria for linking other code with
the library.

  We call this license the "Lesser" General Public License because it
does Less to protect the user's freedom than the ordinary General
Public License.  It also provides other free software developers Less
of an advantage over competing non-free programs.  These disadvantages
are the reason we use the ordinary General Public License for many
libraries.  However, the Lesser license provides advantages in certain
special circumstances.

  For example, on rare occasions, there may be a special need to
encourage the widest possible use of a certain library, so that it
becomes a de-facto standard.  To achieve this, non-free programs must
be allowed to use the library.  A more frequent case is that a free
library does the same job as widely used non-free libraries.  In this
case, there is little to gain by limiting the free library to free
software only, so we use the Lesser General Public License.

  In other cases, permission to use a particular library in non-free
programs enables a greater number of people to use a large body of
free software.  For example, permission to use the GNU C Library in
non-free programs enables many more people to use the whole GNU
operating system, as well as its variant, the GNU/Linux operating
system.

  Although the Lesser General Public License is Less protective of the
users' freedom, it does ensure that the user of a program that is
linked with the Library has the freedom and the wherewithal to run
that program using a modified version of the Library.

  The precise terms and conditions for copying, distribution and
modification follow.  Pay close attention to the difference between a
"work based on the library" and a "work that uses the library".  The
former contains code derived from the library, whereas the latter must
be combined with the library in order to run.

                  GNU LESSER GENERAL PUBLIC LICENSE
   TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

  0. This License Agreement applies to any software library or other
program which contains a notice placed by the copyright holder or
other authorized party saying it may be distributed under the terms of
this Lesser General Public License (also called "this License").
Each licensee is addressed as "you".

  A "library" means a collection of software functions and/or data
prepared so as to be conveniently linked with application programs
(which use some of those functions and data) to form executables.

  The "Library", below, refers to any such software library or work
which has been distributed under these terms.  A "work based on the
Library" means either the Library or any derivative work under
copyright law: that is to say, a work containing the Library or a
portion of it, either verbatim or with modifications and/or translated
straightforwardly into another language.  (Hereinafter, translation is
included without limitation in the term "modification".)

  "Source code" for a work means the preferred form of the work for
making modifications to it.  For a library, complete source code means
all the source code for all modules it contains, plus any associated
interface definition files, plus the scripts used to control
compilation and installation of the library.

  Activities other than copying, distribution and modification are not
covered by this License; they are outside its scope.  The act of
running a program using the Library is not restricted, and output from
such a program is covered only if its contents constitute a work based
on the Library (independent of the use of the Library in a tool for
writing it).  Whether that is true depends on what the Library does
and what the program that uses the Library does.

  1. You may copy and distribute verbatim copies of the Library's
complete source code as you receive it, in any medium, provided that
you conspicuously and appropriately publish on each copy an
appropriate copyright notice and disclaimer of warranty; keep intact
all the notices that refer to this License and to the absence of any
warranty; and distribute a copy of this License along with the
Library.

  You may charge a fee for the physical act of transferring a copy,
and you may at your option offer warranty protection in exchange for a
fee.

  2. You may modify your copy or copies of the Library or any portion
of it, thus forming a work based on the Library, and copy and
distribute such modifications or work under the terms of Section 1
above, provided that you also meet all of these conditions:

    a) The modified work must itself be a software library.

    b) You must cause the files modified to carry prominent notices
    stating that you changed the files and the date of any change.

    c) You must cause the whole of the work to be licensed at no
    charge to all third parties under the terms of this License.

    d) If a facility in the modified Library refers to a function or a
    table of data to be supplied by an application program that uses
    the facility, other than as an argument passed when the facility
    is invoked, then you must make a good faith effort to ensure that,
    in the event an application does not supply such function or
    table, the facility still operates, and performs whatever part of
    its purpose remains meaningful.

    (For example, a function in a library to compute square roots has
    a purpose that is entirely well-defined independent of the
    application.  Therefore, Subsection 2d requires that any
    application-supplied function or table used by this function must
    be optional: if the application does not supply it, the square
    root function must still compute square roots.)

These requirements apply to the modified work as a whole.  If
identifiable sections of that work are not derived from the Library,
and can be reasonably considered independent and separate works in
themselves, then this License, and its terms, do not apply to those
sections when you distribute them as separate works.  But when you
distribute the same sections as part of a whole which is a work based
on the Library, the distribution of the whole must be on the terms of
this License, whose permissions for other licensees extend to the
entire whole, and thus to each and every part regardless of who wrote
it.

Thus, it is not the intent of this section to claim rights or contest
your rights to work written entirely by you; rather, the intent is to
exercise the right to control the distribution of derivative or
collective works based on the Library.

In addition, mere aggregation of another work not based on the Library
with the Library (or with a work based on the Library) on a volume of
a storage or distribution medium does not bring the other work under
the scope of this License.

  3. You may opt to apply the terms of the ordinary GNU General Public
License instead of this License to a given copy of the Library.  To do
this, you must alter all the notices that refer to this License, so
that they refer to the ordinary GNU General Public License, version 2,
instead of to this License.  (If a newer version than version 2 of the
ordinary GNU General Public License has appeared, then you can specify
that version instead if you wish.)  Do not make any other change in
these notices.

  Once this change is made in a given copy, it is irreversible for
that copy, so the ordinary GNU General Public License applies to all
subsequent copies and derivative works made from that copy.

  This option is useful when you wish to copy part of the code of
the Library into a program that is not a library.

  4. You may copy and distribute the Library (or a portion or
derivative of it, under Section 2) in object code or executable form
under the terms of Sections 1 and 2 above provided that you accompany
it with the complete corresponding machine-readable source code, which
must be distributed under the terms of Sections 1 and 2 above on a
medium customarily used for software interchange.

  If distribution of object code is made by offering access to copy
from a designated place, then offering equivalent access to copy the
source code from the same place satisfies the requirement to
distribute the source code, even though third parties are not
compelled to copy the source along with the object code.

  5. A program that contains no derivative of any portion of the
Library, but is designed to work with the Library by being compiled or
linked with it, is called a "work that uses the Library".  Such a
work, in isolation, is not a derivative work of the Library, and
therefore falls outside the scope of this License.

  However, linking a "work that uses the Library" with the Library
creates an executable that is a derivative of the Library (because it
contains portions of the Library), rather than a "work that uses the
library".  The executable is therefore covered by this License.
Section 6 states terms for distribution of such executables.

  When a "work that uses the Library" uses material from a header file
that is part of the Library, the object code for the work may be a
derivative work of the Library even though the source code is not.
Whether this is true is especially significant if the work can be
linked without the Library, or if the work is itself a library.  The
threshold for this to be true is not precisely defined by law.

  If such an object file uses only numerical parameters, data
structure layouts and accessors, and small macros and small inline
functions (ten lines or less in length), then the use of the object
file is unrestricted, regardless of whether it is legally a derivative
work.  (Executables containing this object code plus portions of the
Library will still fall under Section 6.)

  Otherwise, if the work is a derivative of the Library, you may
distribute the object code for the work under the terms of Section 6.
Any executables containing that work also fall under Section 6,
whether or not they are linked directly with the Library itself.

  6. As an exception to the Sections above, you may also combine or
link a "work that uses the Library" with the Library to produce a
work containing portions of the Library, and distribute that work
under terms of your choice, provided that the terms permit
modification of the work for the customer's own use and reverse
engineering for debugging such modifications.

  You must give prominent notice with each copy of the work that the
Library is used in it and that the Library and its use are covered by
this License.  You must supply a copy of this License.  If the work
during execution displays copyright notices, you must include the
copyright notice for the Library among them, as well as a reference
directing the user to the copy of this License.  Also, you must do one
of these things:

    a) Accompany the work with the complete corresponding
    machine-readable source code for the Library including whatever
    changes were used in the work (which must be distributed under
    Sections 1 and 2 above); and, if the work is an executable linked
    with the Library, with the complete machine-readable "work that
    uses the Library", as object code and/or source code, so that the
    user can modify the Library and then relink to produce a modified
    executable containing the modified Library.  (It is understood
    that the user who changes the contents of definitions files in the
    Library will not necessarily be able to recompile the application
    to use the modified definitions.)

    b) Use a suitable shared library mechanism for linking with the
    Library.  A suitable mechanism is one that (1) uses at run time a
    copy of the library already present on the user's computer system,
    rather than copying library functions into the executable, and (2)
    will operate properly with a modified version of the library, if
    the user installs one, as long as the modified version is
    interface-compatible with the version that the work was made with.

    c) Accompany the work with a written offer, valid for at least
    three years, to give the same user the materials specified in
    Subsection 6a, above, for a charge no more than the cost of
    performing this distribution.

    d) If distribution of the work is made by offering access to copy
    from a designated place, offer equivalent access to copy the above
    specified materials from the same place.

    e) Verify that the user has already received a copy of these
    materials or that you have already sent this user a copy.

  For an executable, the required form of the "work that uses the
Library" must include any data and utility programs needed for
reproducing the executable from it.  However, as a special exception,
the materials to be distributed need not include anything that is
normally distributed (in either source or binary form) with the major
components (compiler, kernel, and so on) of the operating system on
which the executable runs, unless that component itself accompanies
the executable.

  It may happen that this requirement contradicts the license
restrictions of other proprietary libraries that do not normally
accompany the operating system.  Such a contradiction means you cannot
use both them and the Library together in an executable that you
distribute.

  7. You may place library facilities that are a work based on the
Library side-by-side in a single library together with other library
facilities not covered by this License, and distribute such a combined
library, provided that the separate distribution of the work based on
the Library and of the other library facilities is otherwise
permitted, and provided that you do these two things:

    a) Accompany the combined library with a copy of the same work
    based on the Library, uncombined with any other library
    facilities.  This must be distributed under the terms of the
    Sections above.

    b) Give prominent notice with the combined library of the fact
    that part of it is a work based on the Library, and explaining
    where to find the accompanying uncombined form of the same work.

  8. You may not copy, modify, sublicense, link with, or distribute
the Library except as expressly provided under this License.  Any
attempt otherwise to copy, modify, sublicense, link with, or
distribute the Library is void, and will automatically terminate your
rights under this License.  However, parties who have received copies,
or rights, from you under this License will not have their licenses
terminated so long as such parties remain in full compliance.

  9. You are not required to accept this License, since you have not
signed it.  However, nothing else grants you permission to modify or
distribute the Library or its derivative works.  These actions are
prohibited by law if you do not accept this License.  Therefore, by
modifying or distributing the Library (or any work based on the
Library), you indicate your acceptance of this License to do so, and
all its terms and conditions for copying, distributing or modifying
the Library or works based on it.

  10. Each time you redistribute the Library (or any work based on the
Library), the recipient automatically receives a license from the
original licensor to copy, distribute, link with or modify the Library
subject to these terms and conditions.  You may not impose any further
restrictions on the recipients' exercise of the rights granted herein.
You are not responsible for enforcing compliance by third parties with
this License.

  11. If, as a consequence of a court judgment or allegation of patent
infringement or for any other reason (not limited to patent issues),
conditions are imposed on you (whether by court order, agreement or
otherwise) that contradict the conditions of this License, they do not
excuse you from the conditions of this License.  If you cannot
distribute so as to satisfy simultaneously your obligations under this
License and any other pertinent obligations, then as a consequence you
may not distribute the Library at all.  For example, if a patent
license would not permit royalty-free redistribution of the Library by
all those who receive copies directly or indirectly through you, then
the only way you could satisfy both it and this License would be to
refrain entirely from distribution of the Library.

If any portion of this section is held invalid or unenforceable under
any particular circumstance, the balance of the section is intended to
apply, and the section as a whole is intended to apply in other
circumstances.

It is not the purpose of this section to induce you to infringe any
patents or other property right claims or to contest validity of any
such claims; this section has the sole purpose of protecting the
integrity of the free software distribution system which is
implemented by public license practices.  Many people have made
generous contributions to the wide range of software distributed
through that system in reliance on consistent application of that
system; it is up to the author/donor to decide if he or she is willing
to distribute software through any other system and a licensee cannot
impose that choice.

This section is intended to make thoroughly clear what is believed to
be a consequence of the rest of this License.

  12. If the distribution and/or use of the Library is restricted in
certain countries either by patents or by copyrighted interfaces, the
original copyright holder who places the Library under this License
may add an explicit geographical distribution limitation excluding those
countries, so that distribution is permitted only in or among
countries not thus excluded.  In such case, this License incorporates
the limitation as if written in the body of this License.

  13. The Free Software Foundation may publish revised and/or new
versions of the Lesser General Public License from time to time.
Such new versions will be similar in spirit to the present version,
but may differ in detail to address new problems or concerns.

Each version is given a distinguishing version number.  If the Library
specifies a version number of this License which applies to it and
"any later version", you have the option of following the terms and
conditions either of that version or of any later version published by
the Free Software Foundation.  If the Library does not specify a
license version number, you may choose any version ever published by
the Free Software Foundation.

  14. If you wish to incorporate parts of the Library into other free
programs whose distribution conditions are incompatible with these,
write to the author to ask for permission.  For software which is
copyrighted by the Free Software Foundation, write to the Free
Software Foundation; we sometimes make exceptions for this.  Our
decision will be guided by the two goals of preserving the free status
of all derivatives of our free software and of promoting the sharing
and reuse of software generally.

                            NO WARRANTY

  15. BECAUSE THE LIBRARY IS LICENSED FREE OF CHARGE, THERE IS NO
WARRANTY FOR THE LIBRARY, TO THE EXTENT PERMITTED BY APPLICABLE LAW.
EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT HOLDERS AND/OR
OTHER PARTIES PROVIDE THE LIBRARY "AS IS" WITHOUT WARRANTY OF ANY
KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE.  THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE
LIBRARY IS WITH YOU.  SHOULD THE LIBRARY PROVE DEFECTIVE, YOU ASSUME
THE COST OF ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

  16. IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN
WRITING WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MAY MODIFY
AND/OR REDISTRIBUTE THE LIBRARY AS PERMITTED ABOVE, BE LIABLE TO YOU
FOR DAMAGES, INCLUDING ANY GENERAL, SPECIAL, INCIDENTAL OR
CONSEQUENTIAL DAMAGES ARISING OUT OF THE USE OR INABILITY TO USE THE
LIBRARY (INCLUDING BUT NOT LIMITED TO LOSS OF DATA OR DATA BEING
RENDERED INACCURATE OR LOSSES SUSTAINED BY YOU OR THIRD PARTIES OR A
FAILURE OF THE LIBRARY TO OPERATE WITH ANY OTHER SOFTWARE), EVEN IF
SUCH HOLDER OR OTHER PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH
DAMAGES.

                     END OF TERMS AND CONDITIONS

           How to Apply These Terms to Your New Libraries

  If you develop a new library, and you want it to be of the greatest
possible use to the public, we recommend making it free software that
everyone can redistribute and change.  You can do so by permitting
redistribution under these terms (or, alternatively, under the terms
of the ordinary General Public License).

  To apply these terms, attach the following notices to the library.
It is safest to attach them to the start of each source file to most
effectively convey the exclusion of warranty; and each file should
have at least the "copyright" line and a pointer to where the full
notice is found.


    <one line to give the library's name and a brief idea of what it does.>
    Copyright (C) <year>  <name of author>

    This library is free software; you can redistribute it and/or
    modify it under the terms of the GNU Lesser General Public
    License as published by the Free Software Foundation; either
    version 2.1 of the License, or (at your option) any later version.

    This library is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
    Lesser General Public License for more details.

    You should have received a copy of the GNU Lesser General Public
    License along with this library; if not, write to the Free Software
    Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA  02110-1301  USA

Also add information on how to contact you by electronic and paper mail.

You should also get your employer (if you work as a programmer) or
your school, if any, to sign a "copyright disclaimer" for the library,
if necessary.  Here is a sample; alter the names:

  Yoyodyne, Inc., hereby disclaims all copyright interest in the
  library `Frob' (a library for tweaking knobs) written by James
  Random Hacker.

  <signature of Ty Coon>, 1 April 1990
  Ty Coon, President of Vice

That's all there is to it!
```

<a id="cargo-notice-362"></a>
#### N362 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
GNU LESSER GENERAL PUBLIC LICENSE

Version 2.1, February 1999

Copyright (C) 1991, 1999 Free Software Foundation, Inc.

51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA

Everyone is permitted to copy and distribute verbatim copies of this license
document, but changing it is not allowed.

[This is the first released version of the Lesser GPL. It also counts as the
successor of the GNU Library Public License, version 2, hence the version
number 2.1.]

Preamble

The licenses for most software are designed to take away your freedom to share
and change it. By contrast, the GNU General Public Licenses are intended to
guarantee your freedom to share and change free software--to make sure the
software is free for all its users.

This license, the Lesser General Public License, applies to some specially
designated software packages--typically libraries--of the Free Software Foundation
and other authors who decide to use it. You can use it too, but we suggest
you first think carefully about whether this license or the ordinary General
Public License is the better strategy to use in any particular case, based
on the explanations below.

When we speak of free software, we are referring to freedom of use, not price.
Our General Public Licenses are designed to make sure that you have the freedom
to distribute copies of free software (and charge for this service if you
wish); that you receive source code or can get it if you want it; that you
can change the software and use pieces of it in new free programs; and that
you are informed that you can do these things.

To protect your rights, we need to make restrictions that forbid distributors
to deny you these rights or to ask you to surrender these rights. These restrictions
translate to certain responsibilities for you if you distribute copies of
the library or if you modify it.

For example, if you distribute copies of the library, whether gratis or for
a fee, you must give the recipients all the rights that we gave you. You must
make sure that they, too, receive or can get the source code. If you link
other code with the library, you must provide complete object files to the
recipients, so that they can relink them with the library after making changes
to the library and recompiling it. And you must show them these terms so they
know their rights.

We protect your rights with a two-step method: (1) we copyright the library,
and (2) we offer you this license, which gives you legal permission to copy,
distribute and/or modify the library.

To protect each distributor, we want to make it very clear that there is no
warranty for the free library. Also, if the library is modified by someone
else and passed on, the recipients should know that what they have is not
the original version, so that the original author's reputation will not be
affected by problems that might be introduced by others.

Finally, software patents pose a constant threat to the existence of any free
program. We wish to make sure that a company cannot effectively restrict the
users of a free program by obtaining a restrictive license from a patent holder.
Therefore, we insist that any patent license obtained for a version of the
library must be consistent with the full freedom of use specified in this
license.

Most GNU software, including some libraries, is covered by the ordinary GNU
General Public License. This license, the GNU Lesser General Public License,
applies to certain designated libraries, and is quite different from the ordinary
General Public License. We use this license for certain libraries in order
to permit linking those libraries into non-free programs.

When a program is linked with a library, whether statically or using a shared
library, the combination of the two is legally speaking a combined work, a
derivative of the original library. The ordinary General Public License therefore
permits such linking only if the entire combination fits its criteria of freedom.
The Lesser General Public License permits more lax criteria for linking other
code with the library.

We call this license the "Lesser" General Public License because it does Less
to protect the user's freedom than the ordinary General Public License. It
also provides other free software developers Less of an advantage over competing
non-free programs. These disadvantages are the reason we use the ordinary
General Public License for many libraries. However, the Lesser license provides
advantages in certain special circumstances.

For example, on rare occasions, there may be a special need to encourage the
widest possible use of a certain library, so that it becomes a de-facto standard.
To achieve this, non-free programs must be allowed to use the library. A more
frequent case is that a free library does the same job as widely used non-free
libraries. In this case, there is little to gain by limiting the free library
to free software only, so we use the Lesser General Public License.

In other cases, permission to use a particular library in non-free programs
enables a greater number of people to use a large body of free software. For
example, permission to use the GNU C Library in non-free programs enables
many more people to use the whole GNU operating system, as well as its variant,
the GNU/Linux operating system.

Although the Lesser General Public License is Less protective of the users'
freedom, it does ensure that the user of a program that is linked with the
Library has the freedom and the wherewithal to run that program using a modified
version of the Library.

The precise terms and conditions for copying, distribution and modification
follow. Pay close attention to the difference between a "work based on the
library" and a "work that uses the library". The former contains code derived
from the library, whereas the latter must be combined with the library in
order to run.

TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

0. This License Agreement applies to any software library or other program
which contains a notice placed by the copyright holder or other authorized
party saying it may be distributed under the terms of this Lesser General
Public License (also called "this License"). Each licensee is addressed as
"you".

A "library" means a collection of software functions and/or data prepared
so as to be conveniently linked with application programs (which use some
of those functions and data) to form executables.

The "Library", below, refers to any such software library or work which has
been distributed under these terms. A "work based on the Library" means either
the Library or any derivative work under copyright law: that is to say, a
work containing the Library or a portion of it, either verbatim or with modifications
and/or translated straightforwardly into another language. (Hereinafter, translation
is included without limitation in the term "modification".)

"Source code" for a work means the preferred form of the work for making modifications
to it. For a library, complete source code means all the source code for all
modules it contains, plus any associated interface definition files, plus
the scripts used to control compilation and installation of the library.

Activities other than copying, distribution and modification are not covered
by this License; they are outside its scope. The act of running a program
using the Library is not restricted, and output from such a program is covered
only if its contents constitute a work based on the Library (independent of
the use of the Library in a tool for writing it). Whether that is true depends
on what the Library does and what the program that uses the Library does.

1. You may copy and distribute verbatim copies of the Library's complete source
code as you receive it, in any medium, provided that you conspicuously and
appropriately publish on each copy an appropriate copyright notice and disclaimer
of warranty; keep intact all the notices that refer to this License and to
the absence of any warranty; and distribute a copy of this License along with
the Library.

You may charge a fee for the physical act of transferring a copy, and you
may at your option offer warranty protection in exchange for a fee.

2. You may modify your copy or copies of the Library or any portion of it,
thus forming a work based on the Library, and copy and distribute such modifications
or work under the terms of Section 1 above, provided that you also meet all
of these conditions:

      a) The modified work must itself be a software library.

b) You must cause the files modified to carry prominent notices stating that
you changed the files and the date of any change.

c) You must cause the whole of the work to be licensed at no charge to all
third parties under the terms of this License.

d) If a facility in the modified Library refers to a function or a table of
data to be supplied by an application program that uses the facility, other
than as an argument passed when the facility is invoked, then you must make
a good faith effort to ensure that, in the event an application does not supply
such function or table, the facility still operates, and performs whatever
part of its purpose remains meaningful.

(For example, a function in a library to compute square roots has a purpose
that is entirely well-defined independent of the application. Therefore, Subsection
2d requires that any application-supplied function or table used by this function
must be optional: if the application does not supply it, the square root function
must still compute square roots.)

These requirements apply to the modified work as a whole. If identifiable
sections of that work are not derived from the Library, and can be reasonably
considered independent and separate works in themselves, then this License,
and its terms, do not apply to those sections when you distribute them as
separate works. But when you distribute the same sections as part of a whole
which is a work based on the Library, the distribution of the whole must be
on the terms of this License, whose permissions for other licensees extend
to the entire whole, and thus to each and every part regardless of who wrote
it.

Thus, it is not the intent of this section to claim rights or contest your
rights to work written entirely by you; rather, the intent is to exercise
the right to control the distribution of derivative or collective works based
on the Library.

In addition, mere aggregation of another work not based on the Library with
the Library (or with a work based on the Library) on a volume of a storage
or distribution medium does not bring the other work under the scope of this
License.

3. You may opt to apply the terms of the ordinary GNU General Public License
instead of this License to a given copy of the Library. To do this, you must
alter all the notices that refer to this License, so that they refer to the
ordinary GNU General Public License, version 2, instead of to this License.
(If a newer version than version 2 of the ordinary GNU General Public License
has appeared, then you can specify that version instead if you wish.) Do not
make any other change in these notices.

Once this change is made in a given copy, it is irreversible for that copy,
so the ordinary GNU General Public License applies to all subsequent copies
and derivative works made from that copy.

This option is useful when you wish to copy part of the code of the Library
into a program that is not a library.

4. You may copy and distribute the Library (or a portion or derivative of
it, under Section 2) in object code or executable form under the terms of
Sections 1 and 2 above provided that you accompany it with the complete corresponding
machine-readable source code, which must be distributed under the terms of
Sections 1 and 2 above on a medium customarily used for software interchange.

If distribution of object code is made by offering access to copy from a designated
place, then offering equivalent access to copy the source code from the same
place satisfies the requirement to distribute the source code, even though
third parties are not compelled to copy the source along with the object code.

5. A program that contains no derivative of any portion of the Library, but
is designed to work with the Library by being compiled or linked with it,
is called a "work that uses the Library". Such a work, in isolation, is not
a derivative work of the Library, and therefore falls outside the scope of
this License.

However, linking a "work that uses the Library" with the Library creates an
executable that is a derivative of the Library (because it contains portions
of the Library), rather than a "work that uses the library". The executable
is therefore covered by this License. Section 6 states terms for distribution
of such executables.

When a "work that uses the Library" uses material from a header file that
is part of the Library, the object code for the work may be a derivative work
of the Library even though the source code is not. Whether this is true is
especially significant if the work can be linked without the Library, or if
the work is itself a library. The threshold for this to be true is not precisely
defined by law.

If such an object file uses only numerical parameters, data structure layouts
and accessors, and small macros and small inline functions (ten lines or less
in length), then the use of the object file is unrestricted, regardless of
whether it is legally a derivative work. (Executables containing this object
code plus portions of the Library will still fall under Section 6.)

Otherwise, if the work is a derivative of the Library, you may distribute
the object code for the work under the terms of Section 6. Any executables
containing that work also fall under Section 6, whether or not they are linked
directly with the Library itself.

6. As an exception to the Sections above, you may also combine or link a "work
that uses the Library" with the Library to produce a work containing portions
of the Library, and distribute that work under terms of your choice, provided
that the terms permit modification of the work for the customer's own use
and reverse engineering for debugging such modifications.

You must give prominent notice with each copy of the work that the Library
is used in it and that the Library and its use are covered by this License.
You must supply a copy of this License. If the work during execution displays
copyright notices, you must include the copyright notice for the Library among
them, as well as a reference directing the user to the copy of this License.
Also, you must do one of these things:

a) Accompany the work with the complete corresponding machine-readable source
code for the Library including whatever changes were used in the work (which
must be distributed under Sections 1 and 2 above); and, if the work is an
executable linked with the Library, with the complete machine-readable "work
that uses the Library", as object code and/or source code, so that the user
can modify the Library and then relink to produce a modified executable containing
the modified Library. (It is understood that the user who changes the contents
of definitions files in the Library will not necessarily be able to recompile
the application to use the modified definitions.)

b) Use a suitable shared library mechanism for linking with the Library. A
suitable mechanism is one that (1) uses at run time a copy of the library
already present on the user's computer system, rather than copying library
functions into the executable, and (2) will operate properly with a modified
version of the library, if the user installs one, as long as the modified
version is interface-compatible with the version that the work was made with.

c) Accompany the work with a written offer, valid for at least three years,
to give the same user the materials specified in Subsection 6a, above, for
a charge no more than the cost of performing this distribution.

d) If distribution of the work is made by offering access to copy from a designated
place, offer equivalent access to copy the above specified materials from
the same place.

e) Verify that the user has already received a copy of these materials or
that you have already sent this user a copy.

For an executable, the required form of the "work that uses the Library" must
include any data and utility programs needed for reproducing the executable
from it. However, as a special exception, the materials to be distributed
need not include anything that is normally distributed (in either source or
binary form) with the major components (compiler, kernel, and so on) of the
operating system on which the executable runs, unless that component itself
accompanies the executable.

It may happen that this requirement contradicts the license restrictions of
other proprietary libraries that do not normally accompany the operating system.
Such a contradiction means you cannot use both them and the Library together
in an executable that you distribute.

7. You may place library facilities that are a work based on the Library side-by-side
in a single library together with other library facilities not covered by
this License, and distribute such a combined library, provided that the separate
distribution of the work based on the Library and of the other library facilities
is otherwise permitted, and provided that you do these two things:

a) Accompany the combined library with a copy of the same work based on the
Library, uncombined with any other library facilities. This must be distributed
under the terms of the Sections above.

b) Give prominent notice with the combined library of the fact that part of
it is a work based on the Library, and explaining where to find the accompanying
uncombined form of the same work.

8. You may not copy, modify, sublicense, link with, or distribute the Library
except as expressly provided under this License. Any attempt otherwise to
copy, modify, sublicense, link with, or distribute the Library is void, and
will automatically terminate your rights under this License. However, parties
who have received copies, or rights, from you under this License will not
have their licenses terminated so long as such parties remain in full compliance.

9. You are not required to accept this License, since you have not signed
it. However, nothing else grants you permission to modify or distribute the
Library or its derivative works. These actions are prohibited by law if you
do not accept this License. Therefore, by modifying or distributing the Library
(or any work based on the Library), you indicate your acceptance of this License
to do so, and all its terms and conditions for copying, distributing or modifying
the Library or works based on it.

10. Each time you redistribute the Library (or any work based on the Library),
the recipient automatically receives a license from the original licensor
to copy, distribute, link with or modify the Library subject to these terms
and conditions. You may not impose any further restrictions on the recipients'
exercise of the rights granted herein. You are not responsible for enforcing
compliance by third parties with this License.

11. If, as a consequence of a court judgment or allegation of patent infringement
or for any other reason (not limited to patent issues), conditions are imposed
on you (whether by court order, agreement or otherwise) that contradict the
conditions of this License, they do not excuse you from the conditions of
this License. If you cannot distribute so as to satisfy simultaneously your
obligations under this License and any other pertinent obligations, then as
a consequence you may not distribute the Library at all. For example, if a
patent license would not permit royalty-free redistribution of the Library
by all those who receive copies directly or indirectly through you, then the
only way you could satisfy both it and this License would be to refrain entirely
from distribution of the Library.

If any portion of this section is held invalid or unenforceable under any
particular circumstance, the balance of the section is intended to apply,
and the section as a whole is intended to apply in other circumstances.

It is not the purpose of this section to induce you to infringe any patents
or other property right claims or to contest validity of any such claims;
this section has the sole purpose of protecting the integrity of the free
software distribution system which is implemented by public license practices.
Many people have made generous contributions to the wide range of software
distributed through that system in reliance on consistent application of that
system; it is up to the author/donor to decide if he or she is willing to
distribute software through any other system and a licensee cannot impose
that choice.

This section is intended to make thoroughly clear what is believed to be a
consequence of the rest of this License.

12. If the distribution and/or use of the Library is restricted in certain
countries either by patents or by copyrighted interfaces, the original copyright
holder who places the Library under this License may add an explicit geographical
distribution limitation excluding those countries, so that distribution is
permitted only in or among countries not thus excluded. In such case, this
License incorporates the limitation as if written in the body of this License.

13. The Free Software Foundation may publish revised and/or new versions of
the Lesser General Public License from time to time. Such new versions will
be similar in spirit to the present version, but may differ in detail to address
new problems or concerns.

Each version is given a distinguishing version number. If the Library specifies
a version number of this License which applies to it and "any later version",
you have the option of following the terms and conditions either of that version
or of any later version published by the Free Software Foundation. If the
Library does not specify a license version number, you may choose any version
ever published by the Free Software Foundation.

14. If you wish to incorporate parts of the Library into other free programs
whose distribution conditions are incompatible with these, write to the author
to ask for permission. For software which is copyrighted by the Free Software
Foundation, write to the Free Software Foundation; we sometimes make exceptions
for this. Our decision will be guided by the two goals of preserving the free
status of all derivatives of our free software and of promoting the sharing
and reuse of software generally.

   NO WARRANTY

15. BECAUSE THE LIBRARY IS LICENSED FREE OF CHARGE, THERE IS NO WARRANTY FOR
THE LIBRARY, TO THE EXTENT PERMITTED BY APPLICABLE LAW. EXCEPT WHEN OTHERWISE
STATED IN WRITING THE COPYRIGHT HOLDERS AND/OR OTHER PARTIES PROVIDE THE LIBRARY
"AS IS" WITHOUT WARRANTY OF ANY KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING,
BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS
FOR A PARTICULAR PURPOSE. THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE
OF THE LIBRARY IS WITH YOU. SHOULD THE LIBRARY PROVE DEFECTIVE, YOU ASSUME
THE COST OF ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

16. IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN WRITING
WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MAY MODIFY AND/OR REDISTRIBUTE
THE LIBRARY AS PERMITTED ABOVE, BE LIABLE TO YOU FOR DAMAGES, INCLUDING ANY
GENERAL, SPECIAL, INCIDENTAL OR CONSEQUENTIAL DAMAGES ARISING OUT OF THE USE
OR INABILITY TO USE THE LIBRARY (INCLUDING BUT NOT LIMITED TO LOSS OF DATA
OR DATA BEING RENDERED INACCURATE OR LOSSES SUSTAINED BY YOU OR THIRD PARTIES
OR A FAILURE OF THE LIBRARY TO OPERATE WITH ANY OTHER SOFTWARE), EVEN IF SUCH
HOLDER OR OTHER PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.
END OF TERMS AND CONDITIONS

How to Apply These Terms to Your New Libraries

If you develop a new library, and you want it to be of the greatest possible
use to the public, we recommend making it free software that everyone can
redistribute and change. You can do so by permitting redistribution under
these terms (or, alternatively, under the terms of the ordinary General Public
License).

To apply these terms, attach the following notices to the library. It is safest
to attach them to the start of each source file to most effectively convey
the exclusion of warranty; and each file should have at least the "copyright"
line and a pointer to where the full notice is found.

<one line to give the library's name and an idea of what it does.>

Copyright (C) <year> <name of author>

This library is free software; you can redistribute it and/or modify it under
the terms of the GNU Lesser General Public License as published by the Free
Software Foundation; either version 2.1 of the License, or (at your option)
any later version.

This library is distributed in the hope that it will be useful, but WITHOUT
ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
FOR A PARTICULAR PURPOSE. See the GNU Lesser General Public License for more
details.

You should have received a copy of the GNU Lesser General Public License along
with this library; if not, write to the Free Software Foundation, Inc., 51
Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA

Also add information on how to contact you by electronic and paper mail.

You should also get your employer (if you work as a programmer) or your school,
if any, to sign a "copyright disclaimer" for the library, if necessary. Here
is a sample; alter the names:

Yoyodyne, Inc., hereby disclaims all copyright interest in

the library `Frob' (a library for tweaking knobs) written

by James Random Hacker.

< signature of Ty Coon > , 1 April 1990

Ty Coon, President of Vice

That's all there is to it!
```

<a id="cargo-notice-363"></a>
#### N363 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
its associated documentation, you agree that you have read, understood, and
will comply with the following terms and conditions:

Permission to use, copy, modify, and distribute this software and its associated
documentation for any purpose and without fee is hereby granted, provided
that the above copyright notice appears in all copies, and that both that
copyright notice and this permission notice appear in supporting documentation,
and that the name of the copyright holder not be used in advertising or publicity
pertaining to distribution of the software without specific, written permission.

THE COPYRIGHT HOLDER DISCLAIM ALL WARRANTIES WITH REGARD TO THIS SOFTWARE,
INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT
SHALL THE COPYRIGHT HOLDER BE LIABLE FOR ANY SPECIAL, INDIRECT OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM THE LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

<a id="cargo-notice-364"></a>
#### N364 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is furnished
to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next
paragraph) shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS
OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF
OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-365"></a>
#### N365 — web-time@1.1.0

Источник: https://static.crates.io/crates/web-time/web-time-1.1.0.crate

```text
Copyright 2023 dAxpeDDa
```

<a id="cargo-notice-366"></a>
#### N366 — web-time@1.1.0

Источник: https://static.crates.io/crates/web-time/web-time-1.1.0.crate

```text
Copyright (c) 2023 dAxpeDDa
```

<a id="cargo-notice-367"></a>
#### N367 — weezl@0.1.12

Источник: https://static.crates.io/crates/weezl/weezl-0.1.12.crate

```text
Copyright (c) HeroicKatora 2020
```

<a id="cargo-notice-368"></a>
#### N368 — which@8.0.6

Источник: https://static.crates.io/crates/which/which-8.0.6.crate

```text
Copyright (c) 2015 fangyuanziti
```

<a id="cargo-notice-369"></a>
#### N369 — windows-collections@0.3.2, windows-core@0.58.0, windows-core@0.62.2, windows-future@0.3.2, windows-link@0.2.1, windows-numerics@0.3.1, windows-registry@0.6.1, windows-result@0.2.0, windows-result@0.4.1, windows-strings@0.1.0, windows-strings@0.5.1, windows-sys@0.61.2, windows-targets@0.52.6, windows-threading@0.2.1, windows@0.58.0, windows@0.62.2, windows_x86_64_msvc@0.52.6

Источник: https://static.crates.io/crates/windows-collections/windows-collections-0.3.2.crate, https://static.crates.io/crates/windows-core/windows-core-0.58.0.crate, https://static.crates.io/crates/windows-core/windows-core-0.62.2.crate, https://static.crates.io/crates/windows-future/windows-future-0.3.2.crate, https://static.crates.io/crates/windows-link/windows-link-0.2.1.crate, https://static.crates.io/crates/windows-numerics/windows-numerics-0.3.1.crate, https://static.crates.io/crates/windows-registry/windows-registry-0.6.1.crate, https://static.crates.io/crates/windows-result/windows-result-0.2.0.crate, https://static.crates.io/crates/windows-result/windows-result-0.4.1.crate, https://static.crates.io/crates/windows-strings/windows-strings-0.1.0.crate, https://static.crates.io/crates/windows-strings/windows-strings-0.5.1.crate, https://static.crates.io/crates/windows-sys/windows-sys-0.61.2.crate, https://static.crates.io/crates/windows-targets/windows-targets-0.52.6.crate, https://static.crates.io/crates/windows-threading/windows-threading-0.2.1.crate, https://static.crates.io/crates/windows/windows-0.58.0.crate, https://static.crates.io/crates/windows/windows-0.62.2.crate, https://static.crates.io/crates/windows_x86_64_msvc/windows_x86_64_msvc-0.52.6.crate

```text
Copyright (c) Microsoft Corporation.
```

<a id="cargo-notice-370"></a>
#### N370 — winnow@0.7.14, winnow@1.0.4

Источник: https://static.crates.io/crates/winnow/winnow-0.7.14.crate, https://static.crates.io/crates/winnow/winnow-1.0.4.crate

```text
The published Cargo.toml declares MIT. A separately named author/copyright notice was not supplied in the inspected package metadata and legal files.
```

<a id="cargo-notice-371"></a>
#### N371 — x11rb-protocol@0.13.2, x11rb@0.13.2

Источник: https://static.crates.io/crates/x11rb-protocol/x11rb-protocol-0.13.2.crate, https://static.crates.io/crates/x11rb/x11rb-0.13.2.crate

```text
Copyright 2019 x11rb Contributers
```

<a id="cargo-notice-372"></a>
#### N372 — xcursor@0.3.11

Источник: https://static.crates.io/crates/xcursor/xcursor-0.3.11.crate

```text
Copyright (c) 2020 Samuele Esposito
```

<a id="cargo-notice-373"></a>
#### N373 — xim-ctext@0.3.0, xim-parser@0.2.2, zed-xim@0.4.0-zed

Источник: https://raw.githubusercontent.com/Riey/xim-rs/65f77e44524ba487285a63aac4080faf2c05b4ed/LICENSE, https://raw.githubusercontent.com/Riey/xim-rs/7300de35a111de2df1a694bf70454532a8419685/LICENSE, https://static.crates.io/crates/zed-xim/zed-xim-0.4.0-zed.crate

```text
Copyright (c) 2020 Riey
```

<a id="cargo-notice-374"></a>
#### N374 — xkbcommon@0.8.0

Источник: https://static.crates.io/crates/xkbcommon/xkbcommon-0.8.0.crate

```text
Copyright (c) 2016 Remi Thebault <remi.thebault@gmail.com>
```

<a id="cargo-notice-375"></a>
#### N375 — xkeysym@0.2.1

Источник: https://static.crates.io/crates/xkeysym/xkeysym-0.2.1.crate

```text
Copyright 2022-2023 John Nunley
```

<a id="cargo-notice-376"></a>
#### N376 — xkeysym@0.2.1

Источник: https://static.crates.io/crates/xkeysym/xkeysym-0.2.1.crate

```text
Copyright (c) 2022-2023 John Nunley
```

<a id="cargo-notice-377"></a>
#### N377 — xmlwriter@0.1.0

Источник: https://static.crates.io/crates/xmlwriter/xmlwriter-0.1.0.crate

```text
Copyright (c) 2019 Reizner Evgeniy
```

<a id="cargo-notice-378"></a>
#### N378 — yeslogic-fontconfig-sys@6.0.1

Источник: https://static.crates.io/crates/yeslogic-fontconfig-sys/yeslogic-fontconfig-sys-6.0.1.crate

```text
Copyright 2019 YesLogic Pty. Ltd.
Copyright 2016 Manuel Reinhardt
Copyright 2014 Austin Bonander
Copyright 2013 The Servo Project Developers.
```

<a id="cargo-notice-379"></a>
#### N379 — zbus@5.19.0, zbus_names@4.3.5, zbus_xml@5.2.1, zvariant@5.15.1

Источник: https://static.crates.io/crates/zbus/zbus-5.19.0.crate, https://static.crates.io/crates/zbus_names/zbus_names-4.3.5.crate, https://static.crates.io/crates/zbus_xml/zbus_xml-5.2.1.crate, https://static.crates.io/crates/zvariant/zvariant-5.15.1.crate

```text
Copyright (c) 2024 Zeeshan Ali Khan & zbus contributors
```

<a id="cargo-notice-380"></a>
#### N380 — zbus-lockstep@0.5.2

Источник: https://static.crates.io/crates/zbus-lockstep/zbus-lockstep-0.5.2.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Luuk van der Duim <luukvanderduim@gmail.com>
Tait Hoyem<tait@tait.tech>
```

<a id="cargo-notice-381"></a>
#### N381 — zcheapstr@1.1.0

Источник: https://static.crates.io/crates/zcheapstr/zcheapstr-1.1.0.crate

```text
Copyright (c) 2026 Zeeshan Ali Khan & zcheapstr contributors
```

<a id="cargo-notice-382"></a>
#### N382 — zed-font-kit@0.14.1-zed

Источник: https://static.crates.io/crates/zed-font-kit/zed-font-kit-0.14.1-zed.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Patrick Walton <pcwalton@mimiga.net>
```

<a id="cargo-notice-383"></a>
#### N383 — zerocopy@0.8.31

Источник: https://static.crates.io/crates/zerocopy/zerocopy-0.8.31.crate

```text
Copyright 2023 The Fuchsia Authors
```

<a id="cargo-notice-384"></a>
#### N384 — zerocopy@0.8.31

Источник: https://static.crates.io/crates/zerocopy/zerocopy-0.8.31.crate

```text
Copyright 2019 The Fuchsia Authors.
```

<a id="cargo-notice-385"></a>
#### N385 — zeroize@1.9.2

Источник: https://static.crates.io/crates/zeroize/zeroize-1.9.2.crate

```text
Copyright (c) 2018-2026 The RustCrypto Project Developers
```

<a id="cargo-notice-386"></a>
#### N386 — zlib-rs@0.6.8

Источник: https://static.crates.io/crates/zlib-rs/zlib-rs-0.6.8.crate

```text
(C) 2024 Trifecta Tech Foundation
```

<a id="cargo-notice-387"></a>
#### N387 — zune-core@0.4.12, zune-jpeg@0.4.21

Источник: https://raw.githubusercontent.com/etemesi254/zune-image/f8fbb123d5ed04441e8324a555bfcda0cb1bd28f/LICENSE.md, https://raw.githubusercontent.com/etemesi254/zune-image/fa2c767a01d7d9373911d0bf63e0588553d67e0e/LICENSE.md

```text
Copyright (c) zune-image developers 

Licensed under the Apache License, Version 2.0
<LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT
license <LICENSE-MIT or http://opensource.org/licenses/MIT>,
at your option. All files in the project carrying such
notice may not be copied, modified, or distributed except
according to those terms
```

<a id="cargo-notice-388"></a>
#### N388 — zune-core@0.5.3, zune-jpeg@0.5.15

Источник: https://static.crates.io/crates/zune-core/zune-core-0.5.3.crate, https://static.crates.io/crates/zune-jpeg/zune-jpeg-0.5.15.crate

```text
Copyright (c) zune-image developers
```

<a id="cargo-notice-389"></a>
#### N389 — zune-inflate@0.2.54

Источник: https://raw.githubusercontent.com/etemesi254/zune-image/69502ce83fdfecdd0beefd677e2abb3781b29d98/LICENSE.md

```text
// Copyright (c) 2022 zune-image developers
// Licensed under the Apache License, Version 2.0
// <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT
// license <LICENSE-MIT or http://opensource.org/licenses/MIT>,
// at your option. All files in the project carrying such
// notice may not be copied, modified, or distributed except
// according to those terms
```

<a id="cargo-notice-390"></a>
#### N390 — zvariant_utils@4.2.0

Источник: https://static.crates.io/crates/zvariant_utils/zvariant_utils-4.2.0.crate

```text
Published Cargo.toml author credits (not a substituted copyright notice):
Zeeshan Ali Khan <zeeshanak@gnome.org>
turbocooler <turbocooler@cocaine.ninja>
```

<a id="cargo-notice-391"></a>
#### N391 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2014, 2015 Collabora, Ltd.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-392"></a>
#### N392 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2013-2014 Collabora, Ltd.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-393"></a>
#### N393 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2014 © Stephen "Lyude" Chandler Paul
    Copyright 2015-2024 © Red Hat, Inc.

    Permission is hereby granted, free of charge, to any person
    obtaining a copy of this software and associated documentation files
    (the "Software"), to deal in the Software without restriction,
    including without limitation the rights to use, copy, modify, merge,
    publish, distribute, sublicense, and/or sell copies of the Software,
    and to permit persons to whom the Software is furnished to do so,
    subject to the following conditions:

    The above copyright notice and this permission notice (including the
    next paragraph) shall be included in all copies or substantial
    portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
    EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
    MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
    NONINFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS
    BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN
    ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
    CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
```

<a id="cargo-notice-394"></a>
#### N394 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2013-2016 Collabora, Ltd.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-395"></a>
#### N395 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2008-2013 Kristian Høgsberg
    Copyright © 2013      Rafael Antognolli
    Copyright © 2013      Jasper St. Pierre
    Copyright © 2010-2013 Intel Corporation
    Copyright © 2015-2017 Samsung Electronics Co., Ltd
    Copyright © 2015-2017 Red Hat Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-396"></a>
#### N396 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2024 Xaver Hugl

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-397"></a>
#### N397 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2019 Sebastian Wick
    Copyright 2019 Erwin Burema
    Copyright 2020 AMD
    Copyright 2020-2024 Collabora, Ltd.
    Copyright 2024 Xaver Hugl
    Copyright 2022-2025 Red Hat, Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-398"></a>
#### N398 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2022 Simon Ser
    Copyright 2022 Red Hat, Inc.
    Copyright 2022 Collabora, Ltd.
    Copyright 2022-2025 Red Hat, Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-399"></a>
#### N399 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2023 Valve Corporation

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-400"></a>
#### N400 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2021 Emmanuel Gil Peyrot
    Copyright © 2022 Xaver Hugl

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-401"></a>
#### N401 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2018 The Chromium Authors
    Copyright 2023 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:
    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.
    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-402"></a>
#### N402 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2018 NXP
    Copyright © 2019 Status Research & Development GmbH.
    Copyright © 2021 Xaver Hugl

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-403"></a>
#### N403 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright (C) 2015 Martin Gräßlin
    Copyright (C) 2015 Marco Martin
    Copyright (C) 2020 Vlad Zahorodnii
    Copyright (C) 2024 Xaver Hugl

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-404"></a>
#### N404 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2018 Simon Ser
    Copyright © 2019 Ivan Molodetskikh
    Copyright © 2024 Neal Gompa

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-405"></a>
#### N405 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2018 Ilia Bozhinov
    Copyright © 2020 Isaac Freund
    Copyright © 2022 wb9688
    Copyright © 2023 i509VCB

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-406"></a>
#### N406 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2015 Martin Gräßlin
    Copyright © 2022 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-407"></a>
#### N407 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2022 Andri Yngvason
    Copyright © 2024 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-408"></a>
#### N408 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2021-2023 Andri Yngvason
    Copyright © 2024 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-409"></a>
#### N409 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2021 Isaac Freund

    The full standard MIT terms are reproduced in section "license-mit" of this document.
```

<a id="cargo-notice-410"></a>
#### N410 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2020 - 2023 Andri Yngvason

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-411"></a>
#### N411 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2019 Christopher Billington
    Copyright © 2020 Ilia Bozhinov
    Copyright © 2022 Victoria Brekenfeld

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-412"></a>
#### N412 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2022 Kenny Levinsen

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-413"></a>
#### N413 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2016 The Chromium Authors.
    Copyright 2017 Intel Corporation
    Copyright 2018 Collabora, Ltd
    Copyright 2021 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-414"></a>
#### N414 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2024 Neal Gompa
    Copyright © 2024 Xaver Hugl
    Copyright © 2024 Matthias Klumpp
    Copyright © 2024 Vlad Zahorodnii

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:
    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.
    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-415"></a>
#### N415 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2021 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-416"></a>
#### N416 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2022 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-417"></a>
#### N417 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2021 Xaver Hugl

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-418"></a>
#### N418 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2020 Aleix Pol Gonzalez <aleixpol@kde.org>
    Copyright © 2020 Carlos Garnacho <carlosg@gnome.org>

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-419"></a>
#### N419 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2023 Carlos Garnacho

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-420"></a>
#### N420 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2018 Mike Blumenkrantz
    Copyright 2018 Samsung Electronics Co., Ltd
    Copyright 2018 Red Hat Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-421"></a>
#### N421 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2016, 2023 Red Hat

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-422"></a>
#### N422 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2023 David Redondo

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-423"></a>
#### N423 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2023-2024 Matthias Klumpp
    Copyright ©      2024 David Edmundson

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-424"></a>
#### N424 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2022 Joshua Ashton

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-425"></a>
#### N425 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2016 Yong Bakos
    Copyright © 2015 Jason Ekstrand
    Copyright © 2015 Jonas Ådahl

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-426"></a>
#### N426 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2015 Samsung Electronics Co., Ltd

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-427"></a>
#### N427 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2012, 2013 Intel Corporation

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-428"></a>
#### N428 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2017 Collabora, Ltd.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-429"></a>
#### N429 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2017 Red Hat Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-430"></a>
#### N430 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2016 The Chromium Authors.
    Copyright 2017 Intel Corporation
    Copyright 2018 Collabora, Ltd

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-431"></a>
#### N431 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2014      Jonas Ådahl
    Copyright © 2015      Red Hat Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-432"></a>
#### N432 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2015, 2021 Red Hat Inc.

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-433"></a>
#### N433 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2015, 2016 Red Hat

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-434"></a>
#### N434 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright 2014 © Stephen "Lyude" Chandler Paul
    Copyright 2015-2016 © Red Hat, Inc.

    Permission is hereby granted, free of charge, to any person
    obtaining a copy of this software and associated documentation files
    (the "Software"), to deal in the Software without restriction,
    including without limitation the rights to use, copy, modify, merge,
    publish, distribute, sublicense, and/or sell copies of the Software,
    and to permit persons to whom the Software is furnished to do so,
    subject to the following conditions:

    The above copyright notice and this permission notice (including the
    next paragraph) shall be included in all copies or substantial
    portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
    EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
    MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
    NONINFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS
    BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN
    ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
    CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
```

<a id="cargo-notice-435"></a>
#### N435 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2012, 2013 Intel Corporation
    Copyright © 2015, 2016 Jan Arne Petersen
    Copyright © 2017, 2018 Red Hat, Inc.
    Copyright © 2018       Purism SPC

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-436"></a>
#### N436 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2018 Simon Ser

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-437"></a>
#### N437 — wayland-protocols@0.32.13

Источник: https://static.crates.io/crates/wayland-protocols/wayland-protocols-0.32.13.crate

```text
Copyright © 2015-2016 Red Hat Inc.

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-438"></a>
#### N438 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2017 David Edmundson

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-439"></a>
#### N439 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2015 Martin Gräßlin
    SPDX-FileCopyrightText: 2015 Marco Martin

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-440"></a>
#### N440 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2015 Martin Gräßlin

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-441"></a>
#### N441 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2024 Xaver Hugl <xaver.hugl@gmail.com>

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-442"></a>
#### N442 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2022 Aleix Pol Gonzalez <aleixpol@kde.org>

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-443"></a>
#### N443 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2008-2011 Kristian Høgsberg
    SPDX-FileCopyrightText: 2010-2011 Intel Corporation
    SPDX-FileCopyrightText: 2012-2013 Collabora, Ltd.
    SPDX-FileCopyrightText: 2015 Sebastian Kügler <sebas@kde.org>
    SPDX-FileCopyrightText: 2021 Méven Car <meven.car@enioka.com>

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-444"></a>
#### N444 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2008-2011 Kristian Høgsberg
    SPDX-FileCopyrightText: 2010-2011 Intel Corporation
    SPDX-FileCopyrightText: 2012-2013 Collabora, Ltd.
    SPDX-FileCopyrightText: 2015 Sebastian Kügler <sebas@kde.org>
    SPDX-FileCopyrightText: 2021 Méven Car <meven.car@enioka.com>
    SPDX-FileCopyrightText: 2023 Xaver Hugl <xaver.hugl@kde.org>

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-445"></a>
#### N445 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2022 Xaver Hugl <xaver.hugl@gmail.com>

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-446"></a>
#### N446 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2021 Aleix Pol Gonzalez <aleixpol@kde.org>

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-447"></a>
#### N447 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2023 Vlad Zahorodnii

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-448"></a>
#### N448 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2019 Aleix Pol Gonzalez <aleixpol@kde.org>

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-449"></a>
#### N449 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2018 Marco Martin

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-450"></a>
#### N450 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2008-2011 Kristian Høgsberg
        SPDX-FileCopyrightText: 2010-2011 Intel Corporation
        SPDX-FileCopyrightText: 2012-2013 Collabora, Ltd.
        SPDX-FileCopyrightText: 2015 Sebastian Kügler <sebas@kde.org>

        SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-451"></a>
#### N451 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2013-2014 Pier Luigi Fiorini

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-452"></a>
#### N452 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2016 Oleg Chernovskiy

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-453"></a>
#### N453 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
This file is part of the plugins of the Qt Toolkit.
        SPDX-FileCopyrightText: 2012 Digia Plc and/or its subsidiary(-ies).
        Contact: http://www.qt-project.org/legal

        SPDX-License-Identifier: BSD-3-Clause
```

<a id="cargo-notice-454"></a>
#### N454 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2012, 2013 Intel Corporation
    SPDX-FileCopyrightText: 2015, 2016 Jan Arne Petersen

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-455"></a>
#### N455 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2012, 2013 Intel Corporation

    SPDX-License-Identifier: MIT-CMU
```

<a id="cargo-notice-456"></a>
#### N456 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2017-2018, NVIDIA CORPORATION. All rights reserved.

    SPDX-License-Identifier: MIT
```

<a id="cargo-notice-457"></a>
#### N457 — wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
SPDX-FileCopyrightText: 2020-2021 Aleix Pol Gonzalez <aleixpol@kde.org>

    SPDX-License-Identifier: LGPL-2.1-or-later
```

<a id="cargo-notice-458"></a>
#### N458 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2018 Simon Ser
    Copyright © 2019 Ivan Molodetskikh

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-459"></a>
#### N459 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2018 Rostislav Pehlivanov

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-460"></a>
#### N460 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2018 Ilia Bozhinov

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-461"></a>
#### N461 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2015 Giulio camuffo
    Copyright © 2018 Simon Ser

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-462"></a>
#### N462 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2018 Drew DeVault

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-463"></a>
#### N463 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2017 Drew DeVault

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-464"></a>
#### N464 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2019 Purism SPC

    Permission to use, copy, modify, distribute, and sell this
    software and its documentation for any purpose is hereby granted
    without fee, provided that the above copyright notice appear in
    all copies and that both that copyright notice and this permission
    notice appear in supporting documentation, and that the name of
    the copyright holders not be used in advertising or publicity
    pertaining to distribution of the software without specific,
    written prior permission.  The copyright holders make no
    representations about the suitability of this software for any
    purpose.  It is provided "as is" without express or implied
    warranty.

    THE COPYRIGHT HOLDERS DISCLAIM ALL WARRANTIES WITH REGARD TO THIS
    SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
    FITNESS, IN NO EVENT SHALL THE COPYRIGHT HOLDERS BE LIABLE FOR ANY
    SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
    WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
    AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
    ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
    THIS SOFTWARE.
```

<a id="cargo-notice-465"></a>
#### N465 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2019 Purism SPC

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-466"></a>
#### N466 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2018 Simon Ser
    Copyright © 2019 Andri Yngvason

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

<a id="cargo-notice-467"></a>
#### N467 — wayland-protocols-wlr@0.3.12

Источник: https://static.crates.io/crates/wayland-protocols-wlr/wayland-protocols-wlr-0.3.12.crate

```text
Copyright © 2019 Josef Gajdusek

    Permission is hereby granted, free of charge, to any person obtaining a
    copy of this software and associated documentation files (the "Software"),
    to deal in the Software without restriction, including without limitation
    the rights to use, copy, modify, merge, publish, distribute, sublicense,
    and/or sell copies of the Software, and to permit persons to whom the
    Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice (including the next
    paragraph) shall be included in all copies or substantial portions of the
    Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
    THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    DEALINGS IN THE SOFTWARE.
```

### Полные дополнительные условия лицензий

Приведённые ниже тексты применяются к компонентам и notices, которые на них ссылаются. Стандартные примеры применения лицензии внутри исходного текста не являются незаполненными copyright notices проекта.

<a id="cargo-license-text-001"></a>
#### T001 — ISC

Компоненты: adler2@2.0.1, enum-iterator@2.3.0

Источник: https://static.crates.io/crates/adler2/adler2-2.0.1.crate, https://static.crates.io/crates/enum-iterator/enum-iterator-2.3.0.crate

```text
Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

<a id="cargo-license-text-002"></a>
#### T002 — BSD conditions

Компоненты: arrayref@0.3.9, mach2@0.6.0

Источник: https://static.crates.io/crates/arrayref/arrayref-0.3.9.crate, https://static.crates.io/crates/mach2/mach2-0.6.0.crate

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the
   distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-license-text-003"></a>
#### T003 — BSD conditions

Компоненты: encoding_rs@0.8.35, lebe@0.5.3, matchit@0.8.4, moxcms@0.8.1, pxfm@0.1.30, subtle@2.6.1, wayland-protocols-plasma@0.3.12

Источник: https://static.crates.io/crates/encoding_rs/encoding_rs-0.8.35.crate, https://static.crates.io/crates/lebe/lebe-0.5.3.crate, https://static.crates.io/crates/matchit/matchit-0.8.4.crate, https://static.crates.io/crates/moxcms/moxcms-0.8.1.crate, https://static.crates.io/crates/pxfm/pxfm-0.1.30.crate, https://static.crates.io/crates/subtle/subtle-2.6.1.crate, https://static.crates.io/crates/wayland-protocols-plasma/wayland-protocols-plasma-0.3.12.crate

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-license-text-004"></a>
#### T004 — Zlib

Компоненты: foldhash@0.2.0, slotmap@1.1.1, zlib-rs@0.6.8

Источник: https://static.crates.io/crates/foldhash/foldhash-0.2.0.crate, https://static.crates.io/crates/slotmap/slotmap-1.1.1.crate, https://static.crates.io/crates/zlib-rs/zlib-rs-0.6.8.crate

```text
This software is provided 'as-is', without any express or implied warranty. In
no event will the authors be held liable for any damages arising from the use of
this software.

Permission is granted to anyone to use this software for any purpose, including
commercial applications, and to alter it and redistribute it freely, subject to
the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim
    that you wrote the original software. If you use this software in a product,
    an acknowledgment in the product documentation would be appreciated but is
    not required.

2. Altered source versions must be plainly marked as such, and must not be
    misrepresented as being the original software.

3. This notice may not be removed or altered from any source distribution.
```

<a id="cargo-license-text-005"></a>
#### T005 — ISC

Компоненты: hyper-rustls@0.27.9, inotify-sys@0.1.8, inotify@0.11.5, libloading@0.8.9, ring@0.17.14, rustls-native-certs@0.8.3, rustls@0.23.39

Источник: https://static.crates.io/crates/hyper-rustls/hyper-rustls-0.27.9.crate, https://static.crates.io/crates/inotify-sys/inotify-sys-0.1.8.crate, https://static.crates.io/crates/inotify/inotify-0.11.5.crate, https://static.crates.io/crates/libloading/libloading-0.8.9.crate, https://static.crates.io/crates/ring/ring-0.17.14.crate, https://static.crates.io/crates/rustls-native-certs/rustls-native-certs-0.8.3.crate, https://static.crates.io/crates/rustls/rustls-0.23.39.crate

```text
Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS
ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.
```

<a id="cargo-license-text-006"></a>
#### T006 — BSD conditions

Компоненты: instant@0.1.13

Источник: https://static.crates.io/crates/instant/instant-0.1.13.crate

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the author nor the names of its contributors may be used
   to endorse or promote products derived from this software without specific
   prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-license-text-007"></a>
#### T007 — BSD conditions

Компоненты: libsqlite3-sys@0.30.1

Источник: https://static.crates.io/crates/libsqlite3-sys/libsqlite3-sys-0.30.1.crate

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of the ZETETIC LLC nor the
      names of its contributors may be used to endorse or promote products
      derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY ZETETIC LLC ''AS IS'' AND ANY
EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL ZETETIC LLC BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-license-text-008"></a>
#### T008 — ISC

Компоненты: rustls-webpki@0.103.13

Источник: https://static.crates.io/crates/rustls-webpki/rustls-webpki-0.103.13.crate

```text
Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

The files under third-party/chromium are licensed as described in
third-party/chromium/LICENSE.
```

<a id="cargo-license-text-009"></a>
#### T009 — BSD conditions

Компоненты: tiny-skia-path@0.11.4, tiny-skia@0.11.4

Источник: https://static.crates.io/crates/tiny-skia-path/tiny-skia-path-0.11.4.crate, https://static.crates.io/crates/tiny-skia/tiny-skia-0.11.4.crate

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

  * Redistributions of source code must retain the above copyright
    notice, this list of conditions and the following disclaimer.

  * Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in
    the documentation and/or other materials provided with the
    distribution.

  * Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived
    from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="cargo-license-text-010"></a>
#### T010 — ISC

Компоненты: untrusted@0.9.0

Источник: https://static.crates.io/crates/untrusted/untrusted-0.9.0.crate

```text
Permission to use, copy, modify, and/or distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
// OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

<a id="cargo-license-text-011"></a>
#### T011 — BSD conditions

Компоненты: zerocopy@0.8.31

Источник: https://static.crates.io/crates/zerocopy/zerocopy-0.8.31.crate

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

<a id="license-apache"></a>
### Apache License 2.0 — полный текст

Официальный общий текст, также включённый в [LICENSE](LICENSE). Авторские уведомления соответствующих компонентов приведены отдельно выше.

```text

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```
