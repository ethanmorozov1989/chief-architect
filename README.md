<h1 align="center">Chief Architect - 3D Home Design and Construction Docs for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a65c2?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Chief Architect - home design software, 3D house plans, construction documents, building design</i></p>

<p align="center"><img src="./assets/cover.png" alt="Chief Architect on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Install Now</h2>

<p align="center">
  <a href="https://ethanmorozov1989.github.io/chief-architect/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Chief Architect

Chief Architect is residential and light commercial design software from Chief Architect, Inc. It builds 3D house models and generates the construction drawings, framing plans, and schedules that building professionals issue for permits and builds.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 2.4 GHz multi-core | 3.0 GHz+ high-clock CPU |
| RAM | 8 GB | 16 GB or more |
| GPU | 1 GB VRAM, DirectX 11 | 4 GB+ VRAM, dedicated card |
| Storage | 10 GB free | SSD with 20 GB free |
| Display | 1280 x 1024 | 1920 x 1080 dual monitors |

## Recipes
​
### Recipe 1: Draw a first floor with walls and doors

Build the shell of a plan from an empty file.

1. Open **File > New Plan** and pick a template matching your unit system.
2. Select the **Wall** tool, choose an exterior wall type, and drag a closed rectangle.
3. Switch to the **Door** tool and click each wall segment to place openings.
4. Press **3D > Create Perspective View** to check the model.

**Gotcha:** Walls snap to the nearest wall type in the Active Defaults, so set exterior and interior defaults before drawing.
​
### Recipe 2: Generate a roof automatically

Let the auto roof builder cover a plan you have already drawn.

1. Confirm all exterior walls form closed rooms on the floor.
2. Open **Build > Roof > Build Roof**.
3. Set pitch, overhang, and fascia on the Roof panel.
4. Click **OK** and inspect the result in a full overview.

**Gotcha:** Auto roof ignores walls flagged as "No Room Definition" or "No Locate," which leaves gaps at bump-outs.

### Recipe 3: Produce a dimensioned floor plan sheet

Lay out a printable plan view with dimensions and a title block.

1. Open **Tools > Layout > Send to Layout** from the floor plan.
2. Choose a layout template and scale, such as 1/4 inch = 1 foot.
3. Drag the plan viewport onto the sheet and add manual dimensions where needed.
4. Fill the title block fields and print to PDF.

**Gotcha:** Auto dimensions follow the dimension default set; changing layers after sending can drop them from the layout.

### Recipe 4: Build stairs between two floors

Connect levels with a straight or L-shaped stair.
​
1. Go to the upper floor and select **Build > Stairs > Straight Stairs**.
2. Click the start point and drag to the landing or floor edge.
3. Open the stair **Specification** dialog to set riser count and tread depth.
4. Adjust the railing on the Railing panel if required.

**Gotcha:** Stairs open a hole in the floor above only when the "Hole in Floor Platform" box is checked in the stair spec.

### Recipe 5: Create a material list takeoff

Pull quantities for framing and finishes from the model.

1. Open **Tools > Materials > Material List**.
2. Choose the floors or the whole plan to include.
3. Select the categories you need, such as Wall Framing or Flooring.
4. Export the list to a spreadsheet with **File > Export**.

**Gotcha:** Material estimates depend on the structural layer settings in wall and floor definitions, so incomplete layers yield short counts.

### Recipe 6: Import a DWG site plan

Trace an existing survey under your new design.

1. Open a new plan and go to **File > Import > Import Drawing (DWG, DXF)**.
2. Set the import scale and units in the import dialog.
3. Place the drawing on a dedicated CAD layer and lock that layer.
4. Draw walls over the imported geometry.

**Gotcha:** A drawing imported at the wrong unit scale cannot be fixed by resizing walls later; set units at import time.

## FAQ

### How do I move a plan between Chief Architect versions?

Save the plan in the older version, then open it in the newer one; files saved in a newer release cannot be opened by an older build.

### Can I send a 3D view to a client without the full program?

Export a 3D viewer file or a walkthrough video from the 3D menu so clients can review the model without installing Chief Architect.

### Why does my plan show a missing wall in 3D but not in plan view?

A wall with "No Room Definition" or a broken room connection will render oddly in 3D; check the room's connection status before rebuilding.

### How do I change the default wall height for the whole floor?

Open the floor's **Default Settings > Floors and Rooms > Current Floor** and edit the ceiling height, which updates all rooms on that level.

## Notes

Chief Architect is a registered trademark of Chief Architect, Inc. Windows is a trademark of Microsoft Corporation. Feature names, menu paths, and file formats referenced here follow the vendor's documentation and may change between releases.

<!-- m:bf4f94c594 -->
