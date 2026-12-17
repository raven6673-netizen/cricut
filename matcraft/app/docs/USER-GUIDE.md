# Kerf User Guide

<img src="images/kerf-logo.png" alt="Kerf logo" width="96">

Kerf is a desktop app for designing projects and cutting, drawing, scoring and engraving them on a Cricut Maker. It runs on your own computer, needs no account and works without an internet connection. Your designs are saved as files on your computer.

This guide covers every part of the app, with step-by-step tutorials. If you are new, read **[Getting started](#1-getting-started)** and **[A tour of the window](#2-a-tour-of-the-window)**, then do **[Tutorial 1](#tutorial-1-your-first-cut-a-vinyl-name-decal)**.

This guide is installed with the app: click **Help** at the top right of the Kerf window to open it in your web browser.

![The Kerf design screen](images/canvas.png)

---

## Contents

1. [Getting started](#1-getting-started)
2. [A tour of the window](#2-a-tour-of-the-window)
3. [Home, projects and tabs](#3-home-projects-and-tabs)
4. [Adding to your design](#4-adding-to-your-design)
5. [Text and fonts](#5-text-and-fonts)
6. [Uploading pictures and files](#6-uploading-pictures-and-files)
7. [Drawing your own shapes: Pen and Nodes](#7-drawing-your-own-shapes-pen-and-nodes)
8. [Editing your design](#8-editing-your-design)
9. [Layers and operations](#9-layers-and-operations)
10. [Print then cut and pattern fills](#10-print-then-cut-and-pattern-fills)
11. [Engraving](#11-engraving)
12. [Prepare mats](#12-prepare-mats)
13. [Connecting your machine](#13-connecting-your-machine)
14. [Cutting](#14-cutting)
15. [Saving, opening and exporting](#15-saving-opening-and-exporting)
16. [Settings](#16-settings)
17. [Tutorials](#17-tutorials)
18. [Keyboard and mouse](#18-keyboard-and-mouse)
19. [Troubleshooting](#19-troubleshooting)
20. [For advanced users](#20-for-advanced-users)

---

## 1. Getting started

### What you need

- A Cricut Maker (the original Maker, Maker 3 or Maker 5), with its power cable and its USB cable.
- A Windows PC, or a Linux PC (Kerf is tested on Bazzite).
- Design Space installed and signed in **once** on a Windows computer (on Linux, Kerf uses the key copied from there). Kerf never uses Design Space to cut, but the Maker only accepts encrypted commands, and Kerf reads the key it needs from the Design Space profile on your computer. You do this once (see [Connecting your machine](#13-connecting-your-machine)).

### Installing on Windows

1. Get the Kerf source folder and open PowerShell in `matcraft\app`.
2. Download the font library (about 2,100 font families, 2.3 GB; you only need to do this once):

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\fetch-fonts.ps1
   ```

3. Close Kerf if it is running, then build and install it:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\install-windows.ps1
   ```

Kerf is installed to `%LOCALAPPDATA%\Programs\Kerf`, with its fonts in a `fonts` folder beside it, and a **Kerf** shortcut with the Kerf logo is put on your desktop and in the Start menu. Run the same install command again to update.

### Installing on Linux (Bazzite)

Kerf runs on Linux as a normal program: no Flatpak and nothing to layer onto the system. It needs a Linux build of Kerf; `docs/LINUX.md` in the source folder says how to make one (on Windows with `build-linux.ps1`, or in a toolbox on the Linux PC).

1. Open a terminal in the Kerf source folder's `matcraft/app` (a git clone, or the Windows drive's copy if it is mounted).
2. If you don't have the font library yet: `bash fetch-fonts.sh` (2.3 GB, once).
3. Close Kerf if it is running, then install it:

   ```bash
   bash install-linux.sh
   ```

4. The installer ends by printing one `sudo` command that lets your account use the machine's USB port (a udev rule). Run it once, then unplug the machine's USB cable and plug it back in.

Kerf goes into `~/.local/share/kerf` (the program, its fonts and this guide), with a `kerf` command in `~/.local/bin` and **Kerf** in the app menu. Run the same install command again to update.

> **Used Kerf when it was called MatCraft?** Nothing is lost. Kerf keeps using your old `Documents\MatCraft` and `%APPDATA%\matcraft` folders while no `Kerf` ones exist, and opens `.matcraft.json` projects; new projects are saved as `.kerf.json`. The installer moves the font library from the old `Programs\MatCraft` folder; you can delete what is left there.

### Where Kerf keeps things

| What | Where |
|---|---|
| Your projects ("My Stuff") | `Documents\Kerf` |
| Settings, your machine and the machine log | `%APPDATA%\kerf` (Windows) or `~/.config/kerf` (Linux) |
| The program and its fonts | `%LOCALAPPDATA%\Programs\Kerf` (Windows) or `~/.local/share/kerf` (Linux) |

You can see both folders in **Settings → General** and **Settings → System**.

---

## 2. A tour of the window

![The parts of the design screen](images/shapes.png)

From top to bottom:

- **Header.** The Kerf name (click the project name under it to rename the project), **Home**, the three steps **Design → Prepare mats → Cut**, a light/dark switch, the machine status (click it to open the Machine panel), **Settings**, **Save**, and **Make it >**, which takes your design to Prepare mats.
- **Tabs.** Each open project has a tab. **+** opens a new one. See [Tabs](#tabs).
- **Edit bar.** Undo and redo, the **Edit**, **Align**, **Arrange** and **Flip** menus, **Offset**, **Warp**, the selected layer's operation (Cut, Draw…) and colour, and its **Size**, **Rotate** and **Position**.
- **Tool bars** appear under the edit bar when they apply: the **Text** bar for text, the **Engrave** bar for engrave layers, the **Print** bar for print then cut layers.
- **Left bar.** **New**, **Shapes**, **Text**, **Upload**, **Projects**, **Pen**, **Nodes**, **Machine** and **Compare**. The first five open a drawer beside the canvas.
- **Canvas.** Your design on a grid with rulers. The light rectangle is the cutting area of your mat (12 × 12 in by default). Zoom with **–**, **+** and **Fit** at the bottom left.
- **Layers panel.** The **Operation** chooser, the list of layers, and the layer tools at the bottom (**Slice**, **Combine**, **Attach**, **Flatten**, **Duplicate**, **Delete**, **Contour**).

### Selecting and moving

- Click a layer on the canvas (or in the Layers list) to select it. Shift-click adds to the selection. Drag on empty canvas to draw a box and select everything inside it.
- Drag a selected layer to move it. Use the arrow keys to nudge it 0.1 in (1 in with Shift).
- The handles on the selection box:
  - **bottom-right arrow**: resize;
  - **top-right circle**: rotate;
  - **top-left ×**: delete;
  - **bottom-left lock**: keep proportions on or off while resizing.
- For exact values, type into **Size**, **Rotate** and **Position** in the edit bar. Click **linked** between width and height to switch it to **free**, so you can change one without the other.

### Moving around the canvas

- Scroll the mouse wheel to zoom, or use **–**, **+** and **Fit**.
- To pan, drag with the middle or right mouse button, or hold **Space** and drag.

---

## 3. Home, projects and tabs

### Home

**Home** in the header opens the home page. It has a search box, buttons for a **Blank canvas**, **Upload image / SVG** and **Project types**, and your recent projects.

![Home page, Studio layout](images/home-studio.png)

There are four home layouts to choose from at the bottom left under **Home layout**: Studio, Gallery, Outcomes and Console. They show the same things arranged differently.

| Gallery | Outcomes | Console |
|---|---|---|
| ![Gallery](images/home-gallery.png) | ![Outcomes](images/home-outcomes.png) | ![Console](images/home-console.png) |

Type in the search box to find project types:

![Searching for "card"](images/home-search.png)

### Project types

**New Project** (or **Project types**) asks what you want to make. Each type chooses a suitable material and mat for you, and items such as bottles, mugs and T-shirts show their design area on the canvas.

![Choosing a project type](images/project-types.png)

| Type | Sizes | Notes |
|---|---|---|
| Blank Canvas | — | Anything you like. |
| Vinyl Decal | Water bottle, notebook, mug, car window, stemware, phone, glass, tumbler, custom | Adhesive vinyl, transfer tape, weeding tool, fine-point blade. |
| Iron-On T-Shirt | Men's, women's, baby bodysuit, child/youth, custom | The design is cut **mirrored** automatically. |
| Card | Folded card (A2), insert card | Cardstock; add a **Score line** for the fold. |
| Cardstock Cutout | Gift tag, bookmark, holder, custom | Heavier card may need two passes. |
| Stickers & Labels | Letter or A4 sheets | Print then cut. |
| Engrave | 11.5 × 11.5 in area | Uses the Engrave Tip (or Engraving Tool on newer models). |
| Iron-on Accessories | Hats, bags, curved items | |
| DTF Transfer | | For a DTF printer; prints the whole design. |

### My Stuff

**My Stuff** lists every project saved in your projects folder, with a picture of each. Search by name, **Refresh**, **Open a file…** from anywhere, or start a **New Project**. Click a project to open it.

![My Stuff](images/my-stuff.png)

### Tabs

You can have several projects open at once. Each has its own tab above the edit bar; click a tab to switch, **+** to open a new one, and **×** to close one. If a project has unsaved changes, Kerf asks before closing its tab. Opening a project that is already open brings its tab to the front.

![Three projects open in tabs](images/tabs.png)

---

## 4. Adding to your design

### Shapes

Click **Shapes** in the left bar, then click a shape to add it: square, circle, triangle, star, heart, hexagon, pentagon, octagon, diamond, rectangle, rounded square, oval, plus, half circle, shield and a score line.

![The Shapes drawer](images/shapes.png)

New shapes get the next colour in the palette. Each colour is cut on its own mat (see [Prepare mats](#12-prepare-mats)), so change the colour (the swatch in the edit bar) to choose which mat a layer goes on.

### Monogram

The **Text** drawer has a **Monogram** maker:

1. Type up to three initials.
2. Choose a style: **Classic** (the middle initial, the surname, is bigger) or **Block**.
3. Choose a frame: **None**, **Circle** or **Square**.
4. Click **Add monogram**.

The monogram is added as one group. Each letter is still text, so you can double-click it to retype it.

![A circle-framed monogram](images/monogram.png)

---

## 5. Text and fonts

### Adding text

1. Click **Text** in the left bar.
2. Type in the box and click **Add text**.

To change the words later, **double-click the text on the canvas** and type. While typing:

- Click to place the cursor; **drag** to highlight part of the text; **double-click** a word to highlight it; **Ctrl+A** highlights everything.
- **Shift + arrow keys**, **Home** and **End** extend the highlight. Typing replaces it.
- **Ctrl+C**, **Ctrl+X**, **Ctrl+V** copy, cut and paste. **Enter** starts a new line. **Esc** finishes.

![Part of the text highlighted](images/select-text.png)

### The Text bar

When a text layer is selected, the Text bar shows:

- the words;
- the **font** (see below);
- **B** (bold) and **I** (italic). If the font has no bold or italic of its own, Kerf makes one;
- **Letter** spacing and **Line** spacing;
- alignment: **Left**, **Center**, **Right**;
- **Curve**: bends the text along an arc (positive bends up, negative down);
- **Ungroup letters**: splits the text into one layer per letter, so you can move them one by one;
- **Ungroup lines** (only for text with more than one line): splits it into one text layer per line.

![The Text drawer and Text bar](images/text-drawer.png)

**Ungroup lines.** Text with several lines can be split into one layer per line with **Ungroup lines** in the Text bar. Each line stays editable text, in the same place.

![Two lines ungrouped into two layers](images/ungroup-lines.png)

### Choosing a font

Click the font name in the Text bar. The list shows each font's name **written in that font**, followed by its name in brackets.

![The font list](images/font-list.png)

- Type to search. **Up** and **Down** try each font live on your text; **Page Up/Down** jump ten at a time; **Enter** keeps the font; **Esc** goes back to the one you had.
- Kerf comes with about 2,100 font families from Google Fonts, all free to use, plus the fonts on your computer.
- **Load a font file…** adds a TTF or OTF font of your own.

### Writing fonts for pens

Fonts marked with a **pencil** in the list are writing fonts: each letter is a single line, drawn by a pen rather than cut as an outline. Kerf includes **ZnikoSL**. Choosing a writing font switches the layer to **Draw** automatically.

![Text in a single-line writing font, set to Draw](images/pen-font.png)

You can load other single-line fonts (SVG-in-OpenType single-line fonts) with **Load a font file…**.

---

## 6. Uploading pictures and files

Click **Upload** in the left bar. You can bring in:

- **SVG** and **DXF** drawings: they come in as outlines, one layer per colour;
- **PNG, JPG, BMP, GIF or WebP** pictures: they open the upload window, where Kerf turns them into cut lines.

Drop files onto the drawer (or anywhere on the window), click **Choose files…**, or type a file's path (or paste SVG text) and click **Upload this**.

![The Upload drawer](images/upload-drawer.png)

### The upload window

![The upload window](images/upload-window.png)

**How should this picture be made?**

- **Cut image**: traces the picture into cut lines. Pictures with several colours become one layer per colour.
- **Print then cut**: keeps the picture to print and cuts around its outline (see [Print then cut](#10-print-then-cut-and-pattern-fills)).
- **Engrave photo**: engraves the picture as rows of lines (see [Engraving](#11-engraving)).

**Clean up**

- **Remove the background colour** and **how much**: takes away the background (usually white). Raise *how much* to remove more of the colours close to it.
- **Swap kept and removed**: keeps the background instead.
- **Click to erase**: tick it, then click any area of the picture to remove it (all the connected, similar-coloured pixels). **Undo erase** takes back the last click, **Clear** takes back all of them.
- **smoothing**: higher gives smoother curves, lower follows the pixels more closely.

**Size**: the width in inches (the height follows).

The preview shows the **Original** and **What will be cut**, side by side or one at a time. **Show cut lines** draws the traced lines. Zoom with the wheel, drag to move, or use **1:1** and **Fit**.

Click **Add to canvas** when it looks right, or **Save as SVG…** to keep the traced lines as a file.

### SVG converter

The Upload drawer also has an **SVG converter**: **Convert files to SVG…** turns photos, drawings and DXF files into cut-ready SVG files saved next to the originals, without adding them to your design.

---

## 7. Drawing your own shapes: Pen and Nodes

### Pen

Click **Pen** in the left bar, then:

- **click** to place a point;
- **click and drag** to make a curve;
- **click the first point** (or press **Enter**) to close and finish the shape;
- **Esc** cancels.

![Drawing with the Pen](images/pen-tool.png)

### Nodes

Select one layer and click **Nodes** to edit its points:

- **drag** a point to move it;
- **double-click** a point to delete it;
- **click an edge** to add a point.

![Editing the points of a star](images/nodes.png)

---

## 8. Editing your design

### Edit menu

| Command | Shortcut |
|---|---|
| Undo / Redo | Ctrl+Z / Ctrl+Y (or Ctrl+Shift+Z) |
| Cut, Copy, Paste | Ctrl+X, Ctrl+C, Ctrl+V |
| Duplicate | Ctrl+D |
| Delete | Delete or Backspace |
| Select all | Ctrl+A |
| Deselect | Esc |

### Align, Arrange, Flip

- **Align**: align left, center horizontally, align right, align top, center vertically, align bottom, center, and distribute horizontally or vertically (three or more layers).
- **Arrange**: send to back, move backward, move forward, send to front.
- **Flip**: flip horizontal, flip vertical.

**Snap to align** (on by default, see Settings → Canvas) shows pink guide lines and snaps to other layers while you move.

### Offset

**Offset** makes a new outline around the selection (or inside it, with a negative distance). It is shown dashed on the canvas until you click **Apply**. Choose **Rounded** or **Sharp** corners.

![Offset with sharp corners](images/offset.png)

### Warp

**Warp** bends the selection into an **Arch**, **Bulge** or **Wave**. Drag **amount** (negative bends the other way); the result is shown dashed on the canvas until you click **Apply**. Text becomes outlines when warped.

![Warp: arch](images/warp.png)

### Combining shapes

Select two or more layers, then:

- **Combine** → **Weld** or **Unite**: join them into one shape (overlaps disappear);
- **Combine** → **Subtract**: cut the top layer's shape out of the ones below;
- **Combine** → **Intersect**: keep only where they overlap;
- **Combine** → **Exclude**: keep everything except where they overlap;
- **Slice** (two layers): cut them into all their separate pieces.

### Contour

**Contour** lets you hide shapes inside a layer (for example the inside of a letter, or a part of a traced picture). Untick a shape to leave it out of the cut; hidden shapes show dashed. **Hide inner shapes** and **Show all** do it in one click.

### Group and Attach

These look alike but do different things:

- **Group** (Ctrl+G, ungroup Ctrl+Shift+G) keeps layers together **on the canvas** so they move and resize as one. Each colour still goes to its own mat.
- **Attach** keeps layers together **on the mat**: they are cut in exactly the positions you see on the canvas, on one mat, even if they are different colours. Use it for a design with several colours that must line up, such as a pen-drawn label inside a cut-out (see [Tutorial 2](#tutorial-2-a-layered-greeting-card)). **Detach** undoes it.

### Colour Sync

The **Colours** button at the top of the Layers panel opens **Colour Sync**. It lists every cut colour and its layers. Since each colour is its own mat, you can reduce the number of mats by moving layers to another colour: **Move to** for one layer, **Move all to** for a whole colour.

![Colour Sync](images/colour-sync.png)

---

## 9. Layers and operations

Every layer has an **operation**: what the machine does with it. Choose it in the Layers panel's **Operation** box or the drop-down in the edit bar.

| Operation | What the machine does | Tool |
|---|---|---|
| **Cut** | Cuts the outline. | Blade in clamp B |
| **Draw** | Draws the outline with a pen or marker. | Pen in clamp A |
| **Score** | Presses a fold line. | Scoring wheel in clamp B |
| **Engrave** | Engraves the design. | Engrave Tip / Engraving Tool in clamp B |
| **Deboss** | Presses the design in. | Debossing tip in clamp B |
| **Wave** | Cuts a wavy edge. | Wavy blade (QuickSwap) in clamp B |
| **Perforate** | Cuts a tear line. | Perforation blade (QuickSwap) in clamp B |
| **Print then cut** | Prints the filled design, then cuts its outline. | Printer, then blade in clamp B |
| **Guide** | Nothing: shown on the canvas only. | — |

In the Layers list, the eye shows or hides a layer (hidden layers are not cut). Click a layer to select it; Shift-click to select several.

---

## 10. Print then cut and pattern fills

**Print then cut** is for stickers, labels and anything printed: you print the design on your home printer, put the sheet on the mat, and the machine cuts around each printed piece.

### Flatten

Select some layers and click **Flatten**. They become one printed image: all set to **Print then cut** and attached together. **Unflatten** turns them back into separate cut layers.

![A flattened design on the print then cut page](images/flatten.png)

### Pattern fills

A print then cut layer can be filled with a **pattern** instead of a plain colour. Select the layer, set it to **Print then cut**, then in the **Print** bar choose **Fill → Pattern**:

- **Pattern**: Stripes, Polka dots, Checks, Gingham, Plaid, Chevron, Waves, Hearts, Stars, Diamonds, or **Your picture** (choose any picture to repeat);
- two colours: the pattern colour and the background (**Swap colours** swaps them);
- **Repeat**: the size of one repeat of the pattern;
- **Angle**: turns the pattern.

**Fill → Colour** goes back to a plain colour.

![Ten pattern fills](images/patterns.png)

The pattern keeps its size when you resize the layer. It prints exactly as it shows:

![The same patterns on the print then cut page](images/print-mat.png)

> **Note:** Kerf prepares and saves the print page (Prepare mats → **Save mats as SVG files**, then print it at 100 %). Cutting printed sheets automatically, using the sensor marks, is not finished yet.

---

## 11. Engraving

Choose the **Engrave** project type (everything you add to it is engraved), or set any layer to **Engrave**. The **Engrave** bar then sets how it's engraved:

- **Outline**: along the outline only;
- **Fill**: the whole shape, with a line pattern (horizontal, vertical, grid, slashes, cross-hatch and more), **Spacing** between lines, an **Edge margin**, and the fill rule (**Non-zero** or **Even-odd**) for overlapping outlines;
- **Photo** (for uploaded pictures): rows of lines, closer where the picture is darker, with **Line spacing**, **Brightness** and **Swap light and dark**.

![An engrave project with filled shapes and text](images/engrave.png)

In an Engrave project, the dashed area on the canvas is the engraving area. Place your material on the mat where it sits on the screen and tape all four sides so it can't shift.

---

## 12. Prepare mats

Click **Make it >** to prepare your mats.

![Prepare mats](images/prepare-mats.png)

**The mats** (left). Kerf makes one mat for each cut colour, and a print then cut page if you have printed layers. Click a mat to see it. The count turns red if something doesn't fit.

**The mat** (middle). Your pieces are laid out on the mat, leaving a margin. You can:

- **drag a piece** to place it by hand. It is cut exactly where you put it.
- **move a piece to another mat**: click it (or right-click it) and choose **Move to another mat** → any other mat, or **A new mat**. The piece keeps its colour and goes into the next free spot.
- **Reset positions** puts every piece back where Kerf placed it.

| A piece moved by hand | The star moved onto the heart's mat |
|---|---|
| ![A piece placed by hand](images/mat-move.png) | ![Moving a piece to another mat](images/mat-between.png) |

**Settings** (right):

- **Material**: choose what you're cutting. The pressure and number of passes are set for it. There are 17 materials built in (printer paper, cardstock, vinyl, iron-on, sticker paper, felt, fabric, faux leather, chipboard, balsa, craft foam, magnet sheet, and engraving materials), plus your own (see [Settings → Machines](#16-settings)).
- **Load these tools**: the tools the design needs, in clamp order.
- **Mat**: 12 × 12 in, 12 × 24 in, or the card mat. **Mirror the design** for iron-on (turned on for you in iron-on projects).
- **Send to machine**: **Go** (see [Cutting](#14-cutting)), **Connect machine**, and **Save mats as SVG files** to keep a copy of each mat.

**Back to canvas** returns to your design.

---

## 13. Connecting your machine

Click the machine status in the header (or **Machine** in the left bar) to open the **Machine** panel.

![The Machine panel](images/machine.png)

### First time: the encryption key

The Maker only accepts encrypted commands. Kerf reads the key from your Design Space profile:

1. Make sure Design Space has run and signed in on this computer at least once.
2. In the Machine panel, open **Encryption** and click **Import from Design Space profile**.

You only need to do this once per machine.

**On Linux**, Design Space doesn't run, so get the key on a Windows PC first (the steps above), then copy `machine.json` from Kerf's Windows settings folder (`%APPDATA%\kerf`, or `%APPDATA%\matcraft` from before the rename) into `~/.config/kerf/` on the Linux PC. It holds the key and your machine settings. Do this while Kerf is closed.

### Connecting

Choose how the machine is connected:

- **USB cable** (Windows and Linux): plug it in and turn the machine on. **Port** can stay on **Find automatically**; **Test USB** checks the cable.
- **Bluetooth (Linux)**: turn on Bluetooth and the machine, then **Pair and trust now**.
- **Serial device**: a named serial port.
- **Demo machine**: a pretend machine that answers every command, to try the app without a Maker.

Click **Connect**. The status turns green and shows **Ready for commands**.

![Connected (here to the demo machine)](images/machine-demo.png)

**Serial number & activation** reads the machine's serial number over USB. Kerf never pretends to be another machine: using someone else's serial would stop their machine working, so it isn't offered.

### Other things in the Machine panel

- **Cut pressure** and **Mat margin**: advanced overrides. Leave the margin at 0.25 in to match Design Space's placement.
- **Load / unload mat**: feeds a mat in or ejects it (the same as the machine's Load button).
- **Commands**: maintenance commands such as **Home the blade turn** and **Wake / flush**.
- The **log** at the bottom shows every message to and from the machine. It is also saved to `machine-log.txt` in the settings folder, which helps if something goes wrong.

Tick **Autoconnect** in Settings → Machines to connect when Kerf starts.

---

## 14. Cutting

1. In **Prepare mats**, check the **Material** and **Load these tools**.
2. Put the material on the mat, push the mat against the guides and press the machine's **Load** button (or **Load / unload mat** in the Machine panel).
3. Click **Go**.
4. When the machine's **Go** button flashes, press it.

![Cutting in progress](images/cut-progress.png)

While it cuts, keep the machine powered and don't move the mat. **Stop cutting** stops it.

If the design uses more than one tool (for example **Draw** and **Cut**), each is done in its own pass. Between passes Kerf tells you which tool to load; change it and press **Continue**.

When it's finished, click **Done** to unload the mat. If you have more mats, click the next one in the list on the left and repeat from step 2.

![Cut complete](images/cut-finished.png)

---

## 15. Saving, opening and exporting

- **Save** (header) saves the project to My Stuff, or back where you opened it from.
- Kerf also **autosaves** every minute to My Stuff (Settings → General).
- The **Projects** drawer has **Save**, **Open**, **Browse…** and **Export design as SVG…** (one SVG with every visible layer, in millimetres).
- Projects are saved as `.matcraft.json` files, pictures and patterns included. Open them from My Stuff or **Open a file…**.

![The Projects drawer](images/projects-drawer.png)

---

## 16. Settings

**Settings** is in the header.

| General | Machines |
|---|---|
| ![General](images/settings-0.png) | ![Machines](images/settings-1.png) |

**General**: language, **Autosave** every minute, **Appearance** (light or dark), the projects folder, and the version.

**Machines**: your machine and its **Model** (Maker, Maker 3, Maker 5), **Autoconnect**, **Custom material settings** (name, tool, pressure and passes; your materials appear at the end of the material list), and **Remove this machine**.

| Canvas | Load Type | System |
|---|---|---|
| ![Canvas](images/settings-2.png) | ![Load Type](images/settings-3.png) | ![System](images/settings-4.png) |

**Canvas**: the grid (full, partial or none), **Units** (inches or metric), whether to show the **Operation type** in the edit bar, and **Snap to align**.

**Load Type**: the default mat for each model (none for Smart Materials on newer models, 12 × 12 in, 12 × 24 in, or the card mat) and the **Print then cut page size** (Letter, A4, Legal, Tabloid or A3), with its printable area.

**System**: your computer, the number of fonts found, the settings folder, and the third-party parts Kerf is built with.

---

## 17. Tutorials

### Tutorial 1: Your first cut, a vinyl name decal

You'll cut a name in adhesive vinyl for a water bottle.

1. **Home → New Project → Vinyl Decal → Water Bottle (24 oz)**, then **Start Designing**. The design area for the bottle is shown on the canvas.
2. Click **Text** in the left bar, type your name and click **Add text**.
3. Click the font name in the Text bar and search for a script font, for example **Pacifico**. Press **Enter** to keep it.
4. Drag the resize handle until the name fits the design area. Check its width in the edit bar's **Size**.
5. Script letters overlap, and overlapping letters would be cut apart. Click **Ungroup letters** in the Text bar, keep all the letters selected (drag a box around them), and choose **Combine → Weld** so the name cuts as one piece.
6. Click **Make it >**. **Adhesive vinyl** is already chosen as the material.
7. Put the vinyl on the mat, coloured side up. Load the mat, click **Go**, and press the machine's flashing **Go** button.
8. Click **Done** to unload. Weed away the extra vinyl, put transfer tape on the name and apply it to the bottle.

### Tutorial 2: A layered greeting card

A folded A2 card (4.25 × 5.5 in when folded) with a heart cut out of the front, a score line for the fold and a pen-written message.

1. **New Project → Card → Folded Card**. **Cardstock (medium)** is chosen for you.
2. Add a **Rectangle** from Shapes. In the edit bar, click **linked** (it changes to **free**) and set its **Size** to W 8.5 in, H 5.5 in. This is the card.
3. Add a **Score line**. Set **Rotate** to 90 deg, its height to 5.5 in, and move it to the middle of the card (4.25 in from the card's left edge). Score lines are set to **Score** automatically.
4. Add a **Heart**, make it about 2 in wide, and place it on the right half (the front).
5. Add text, for example "Happy Birthday", and choose a **writing font** (marked with a pencil, such as ZnikoSL). The layer switches to **Draw**. Place it on the left half (the inside).
6. Select everything (**Ctrl+A**) and click **Attach**, so the cut-out, the fold and the message are all made on one mat exactly where you placed them.
7. **Make it >**. **Load these tools** lists a pen, the scoring wheel and the fine-point blade.
8. Put the pen in clamp A and click **Go**. Kerf does each tool in its own pass: between passes it tells you which tool to load. Change it and press **Continue**.
9. **Done**, then fold the card along the score line.

### Tutorial 3: Trace a logo from a picture

1. Click **Upload** and choose a PNG or JPG of the logo.
2. In the upload window choose **Cut image**.
3. The white background is removed automatically. If some background is left, raise **how much**.
4. To remove a part you don't want (a small spot, or a box around the logo), tick **Click to erase** and click it. **Undo erase** if you click the wrong part.
5. Check **What will be cut**: dark areas are cut, the checkerboard is removed.
6. Set the **Width** and click **Add to canvas**. A logo with several colours comes in as one layer per colour, grouped.
7. To cut every colour on one mat, select them all and **Attach**. To cut fewer mats, use **Colours** (Colour Sync) to move layers onto the same colour.

### Tutorial 4: Pattern-filled stickers

1. **New Project → Stickers & Labels → Decorative Stickers (Letter)**.
2. Add some shapes (hearts, stars, circles) and arrange them on the page.
3. Select a shape, set it to **Print then cut**, and in the Print bar choose **Fill → Pattern**. Pick a pattern, its two colours and the repeat size. Do the same for the other shapes.
4. **Make it >**. The shapes are laid out on the print then cut page, inside the printable area for your page size (Settings → Load Type).
5. **Save mats as SVG files** and print the page at **100 %** scale on sticker paper.

> Cutting the printed sheet with the sensor marks is not finished yet. Until it is, cut the stickers out by hand, or use the saved page in another app.

### Tutorial 5: Engrave a metal tag

1. **New Project → Engrave**. The dashed square is the engraving area.
2. Add a **Rounded square** for the tag's outline. It is set to **Engrave** automatically; leave it on **Outline** in the Engrave bar.
3. Add text (a name or a phone number) and a heart. Set the heart to **Fill**, with **Cross-hatch** and a spacing of 0.06 in.
4. **Make it >**. **Aluminum sheet (engrave)** is chosen for you; change it if you are engraving something else.
5. Put the Engrave Tip in clamp B. Place the metal on the mat exactly where the design sits on the screen and tape all four sides.
6. **Go**, then **Done**.

### Tutorial 6: An iron-on T-shirt

1. **New Project → Iron-On T-Shirt → Men's T-Shirt, Large**. The design will be cut **mirrored**; you'll see this in Prepare mats (**Mirror the design** is ticked).
2. Add your design (text, shapes or an upload).
3. **Make it >**. **Iron-on (heat transfer)** is chosen for you.
4. Put the iron-on on the mat **shiny side down**, load it and **Go**.
5. Weed the design and press it onto the shirt with a heat press or iron.

### Tutorial 7: Several projects at once

1. With a project open, click **+** next to its tab to start another.
2. Open a saved project from **My Stuff**: it opens in a new tab, and your other project stays open.
3. Switch between tabs at any time. Each keeps its own design, undo history and mat layout.
4. Close a tab with **×**. If it has unsaved changes, Kerf asks whether to save first.

---

## 18. Keyboard and mouse

| Action | Keys / mouse |
|---|---|
| Undo / Redo | Ctrl+Z / Ctrl+Y or Ctrl+Shift+Z |
| Copy / Cut / Paste | Ctrl+C / Ctrl+X / Ctrl+V |
| Duplicate | Ctrl+D |
| Select all | Ctrl+A |
| Deselect | Esc |
| Delete | Delete or Backspace |
| Group / Ungroup | Ctrl+G / Ctrl+Shift+G |
| Nudge | Arrow keys (0.1 in), Shift + arrows (1 in) |
| Add to the selection | Shift-click |
| Select with a box | Drag on empty canvas |
| Zoom | Mouse wheel, or – / + / Fit |
| Pan | Middle or right mouse drag, or Space + drag |
| Type into text | Double-click it |
| Highlight a word / everything | Double-click / Ctrl+A (while typing) |
| Font list | Up / Down to try, Page Up / Down to jump, Enter to keep, Esc to go back |
| Pen | Click for a point, drag for a curve, Enter or click the first point to finish, Esc to cancel |
| Nodes | Drag to move, double-click to delete, click an edge to add |

---

## 19. Troubleshooting

**"Machine not connected" and Connect does nothing.**
Make sure the machine is on and the USB cable is plugged in, then click **Test USB**. On Linux (Bazzite), if the port won't open, run the `sudo` command that `install-linux.sh` printed (it installs Kerf's udev rule), then unplug the USB cable and plug it back in. Adding your account to the `dialout` group and logging out and back in works too.

**The machine doesn't respond to commands, or the log shows encryption errors.**
Import the key again: Machine panel → **Encryption** → **Import from Design Space profile**. Design Space must have signed in on this computer at least once.

**"Some pieces don't fit on this mat."**
Make the pieces smaller, choose the 12 × 24 in mat, or move some pieces to another mat (**Move to another mat → A new mat**).

**Too many mats.**
Each cut colour is its own mat. Use **Colours** (Colour Sync) to move layers to fewer colours, **Attach** layers that should be cut together, or move pieces between mats in Prepare mats.

**Cut lines are in the wrong place on the material.**
Pieces are cut where they show on the mat preview. If you dragged pieces by hand, check them, or click **Reset positions**. Leave the **Mat margin** at 0.25 in.

**A traced picture lost thin lines, or kept background.**
In the upload window, lower or raise **how much**, use **Click to erase** for leftover background, and lower **smoothing** for fine details.

**The font list shows "Looking for fonts on this computer…".**
Kerf reads its fonts in the background when it starts. It takes about a second (longer the very first time).

**Something went wrong while cutting.**
The machine log (Machine panel) shows what was sent and received, and it is saved to `machine-log.txt` in the settings folder (Settings → System shows where).

---

## 20. For advanced users

### Compare

**Compare** in the left bar shows a table of every Design Space feature next to what Kerf does, marked *Same*, *Partly*, *Not yet* or *Only here*, with a second tab on how the machine is driven.

![Compare](images/compare.png)

### Command-line options

Kerf accepts a few options, mostly for testing:

| Option | What it does |
|---|---|
| `--size 1400x900` | Open at a set window size. |
| `--screenshot file.png` | Draw a few frames, save a picture of the window and quit. |
| `--feature selftest` | Run the built-in self-test (about 110 checks of the design, mat and file features) and print PASS/FAIL for each. Set `KERF_SELFTEST_DIR` to choose where its files go. |
| `--demo` | Connect to the demo machine on start. |
| `--machine`, `--make`, `--compare`, `--settings N`, `--drawer NAME` | Open that screen. |

---

*Kerf is an independent app. It is not made by, or affiliated with, Cricut, Inc. "Cricut", "Maker" and "Design Space" are trademarks of Cricut, Inc., used here only to say which machine and software Kerf works with.*
