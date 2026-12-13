<h1 align="center">Autodesk Bifrost 2026 - Procedural Simulation and Render Tool on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6366f1?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Autodesk Bifrost 2026 - procedural geometry, particle simulation, fluid solver, node graphs</i></p>

<p align="center"><img src="./assets/cover.png" alt="Autodesk Bifrost 2026 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open the Setup Guide</h2>

<p align="center">
  <a href="https://tran-nitin.github.io/autodesk-bifrost-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Autodesk Bifrost 2026 is a node graph simulator for procedural geometry, particles, and fluids on Windows.
* You build a graph, wire up emitters and colliders, then simulate or render the result.
* After you press Start, the timeline plays the cached simulation and the viewport shows the result.

## First 3 clicks

1. Click File > New Graph and choose the Bifrost Graph template from the dialog.
2. Drag an emitter node onto the canvas and click the Aero solver to connect it.
3. Press Spacebar to start the simulation and watch the viewport update frame by frame.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New Bifrost graph |
| Ctrl+S | Save current graph |
| Ctrl+O | Open existing graph |
| Spacebar | Play or pause simulation |
| F5 | Render current frame |
| F6 | Render animation sequence |
| Ctrl+D | Duplicate selected node |
| Ctrl+G | Group selected nodes |
| Tab | Open node search palette |
| Ctrl+R | Reset simulation cache |

## Next steps

* **Customize the output folder** - point render output and cache paths to a fast local drive.
* **Bake the simulation** - cache frames to disk before a final render pass.
* **Build a reusable compound** - wrap a working graph into a single node for later scenes.
​
## FAQ
​
### How do I cache a simulation before rendering?

Open the Cache menu, choose Write Cache, and set a frame range. Cached frames then play back without re-solving and feed the renderer directly.
​
### Can I drive Bifrost nodes with values from the host scene?

Yes. Expose a parameter on an input node, then connect or reference scene attributes so the graph reacts to animation and constraints.

### Why is my simulation running slowly?

Check the voxel size and particle count in the solver node. Larger voxels and fewer particles solve faster, and caching frames first avoids repeated computes.

## Notes

Autodesk Bifrost is a product of Autodesk, Inc. Windows is a trademark of Microsoft Corporation. All product names and trademarks belong to their respective owners.

<!-- m:7e9a91c7be -->

