<h1 align="center">Ansys Twin Builder 2024 R2 - Digital Twin Simulation Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-44cc11?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Ansys Twin Builder 2024 R2 - digital twin, reduced-order models, system simulation, ROM builder</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ansys Twin Builder 2024 R2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Launch the Installer</h2>
​
<p align="center">
  <a href="https://kurttatiana85.github.io/ansys-twin-builder-2024-r2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Ansible Twin Builder constructs and validates digital twins by fusing reduced-order models with system-level design.
* On day one you assemble a twin from ROM blocks, wire the system schematic, and run a transient simulation.
* After you press Solve, the console reports convergence and plots stream into the results pane for review.

## First 3 clicks

1. Click File > New > Twin Builder Project and choose a blank system schematic.
2. Drag a ROM block from the ROM Library palette onto the canvas and double-click it to load a reduced-order model.
3. Press F5 (Solve) to run the simulation and watch the results plot populate.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New twin project |
| Ctrl+S | Save project |
| Ctrl+O | Open project |
| F5 | Solve simulation |
| F9 | Build ROM from snapshot |
| Ctrl+R | Open ROM library palette |
| Ctrl+Shift+S | Save project as |
| Ctrl+E | Open schematic editor |
| F7 | Validate schematic connections |
| Ctrl+L | Load ROM model into block |

## Next steps

* **Build a custom ROM** - Snapshot a 3D result in Ansys Mechanical and export it into the ROM Builder.
* **Wire a control loop** - Add a PID block from the Controls palette and close the loop around your twin.
* **Run a parametric sweep** - Configure design points in the Solve setup to compare twin behavior across cases.

## FAQ
​
### Can Twin Builder import FMUs from other tools?
Yes. Use File > Import > FMU to load Functional Mock-up Units and connect them as blocks on the schematic alongside native ROM components.

### What file format do exported twins use?
Twins export as SML, FMU, or compiled DLL depending on the target deployment, selected under File > Export > Twin.

### Does Twin Builder require a separate ROM license?
ROM generation and twin export draw on Twin Builder licensing; check the installed license server for ROM Builder entitlements before building large models.

## Notes

Ansys and Twin Builder are trademarks of Ansys, Inc. This page is an independent quick-start reference and is not affiliated with or endorsed by Ansys, Inc.

<!-- m:e69341898f -->
