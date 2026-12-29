# Notices for the Windows package

FruitBridge's own code: Copyright (c) 2026 ftaj, GPL-3.0-or-later. The text is in `LICENSE`. The source of this package is the tag of the same release at https://github.com/f-taj/FruitBridge.

| Part | Terms and source |
|---|---|
| `plugins/FruitBridge/ffmpeg.exe`: FFmpeg 9.1, the "full" build by Gyan Doshi, unchanged | GPL-3.0. Copyright (c) 2000-2026 the FFmpeg developers. Build and the sources it was made from: https://github.com/GyanD/codexffmpeg/releases/tag/9.1. FFmpeg's source: https://github.com/FFmpeg/FFmpeg/releases/tag/n9.1. SHA-256 of the program: `3ab4a9c404504ebff6662d6a48661db952f88ee7fb7d5949a711cad7a763b2cf` |
| `plugins/FruitBridge/tools/scrcpy`: the server and ADB from the official scrcpy 5.1 for Windows, unchanged | scrcpy: Apache-2.0, text in `LICENSE.txt` beside it, https://github.com/Genymobile/scrcpy/releases/tag/v5.1. ADB: The Android Open Source Project, Apache-2.0 and the notices of the Android SDK Platform-Tools |
| The turning 3D phone in `FruitBridge.asi`, adapted from Pocket-iOS by FaZeBuns, revision `1da299c`, itself a change to LarpCity | GPL-3.0-or-later, the text in `LICENSE`. https://github.com/FaZeBuns and https://github.com/larpcity/larp |
| The smooth turn and the hand that holds the 3D phone in `FruitBridge.asi`, adapted from PengVIn, commit `6e797634` (`phone/turn.rs`, `phone/grip.rs`, `phone/grip/hands.rs`) | GPL-3.0, the text in `LICENSE`. Source: Radicle `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b` |
| VISE headers and the table of its menu's functions in `FruitBridge.asi`, and the phone-folder lifecycle adapted in `scripts/fruitbridge.luau` | MIT, text below. https://github.com/letilav0/VISE |
| Letters with accents, Greek and Cyrillic on the cards (`scripts/lib/fruitbridge-letters.png`), a picture made from Noto Sans | SIL Open Font License 1.1, Copyright 2022 The Noto Project Authors, text below. https://github.com/notofonts/latin-greek-cyrillic |

Not included: VISE, any Google software or Android image, any game or port. `setup-android.ps1` gets Google's files from Google after you accept Google's terms.

## VISE

```
MIT License

Copyright (c) 2026 letilav0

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

## Noto Sans

```
Copyright 2022 The Noto Project Authors (https://github.com/notofonts/latin-greek-cyrillic)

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
