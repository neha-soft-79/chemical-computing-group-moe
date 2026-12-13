<h1 align="center">Chemical Computing Group Moe - Molecular Modeling and Simulation Platform for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Chemical Computing Group Moe - molecular modeling, pharmacophore analysis, protein-ligand docking, molecular dynamics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Chemical Computing Group Moe on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Run the Setup</h2>

<p align="center">
  <a href="https://neha-soft-79.github.io/chemical-computing-group-moe/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Chemical Computing Group Moe

Chemical Computing Group MOE is a commercial molecular modeling and simulation environment from the Chemical Computing Group, used in drug discovery for structure preparation, pharmacophore elucidation, docking, and molecular dynamics on Windows workstations.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core x86-64 | 8+ core x86-64 |
| RAM | 8 GB | 32 GB |
| GPU | OpenGL 3.3 capable | Dedicated GPU with 4 GB VRAM |
| Storage | 20 GB free | 50 GB SSD |
| Display | 1920x1080 | 2560x1440 or higher |

## Recipes
​
### Recipe 1: Prepare a protein structure for docking

Clean a PDB entry so the binding site is ready for a ligand.

1. Open the protein file with **File > Open** and select the PDB.
2. Run **Compute > Prepare > Structure Preparation** and step through the wizard.
3. Fix missing residues and alternate locations, then protonate at the target pH.
4. Save the prepared structure as a `.moe` file for reuse.
​
**Gotcha:** Waters and co-crystallized ligands are not removed automatically, so delete them in the wizard if the site should be empty.

### Recipe 2: Build a pharmacophore query from an active ligand

Generate a pharmacophore model to screen a compound library.

1. Load the active compound with **File > Open**.
2. Open **Compute > Pharmacophore > Pharmacophore Elucidation**.
3. Select the ligand set and choose the features to include, then run the elucidation.
4. Review the candidate models and export the best one as a pharmacophore query file.

**Gotcha:** Elucidation needs several diverse actives to converge, so a single ligand often yields a query that is too specific.

### Recipe 3: Run a protein-ligand docking calculation

Dock a ligand into a prepared binding site and score the poses.

1. Open the prepared receptor and confirm the site with **Compute > Docking > Docking**.
2. Load the ligand from a `.mdb` or `.sdf` file and set the placement method.
3. Configure scoring and the number of poses, then start the docking run.
4. Inspect the top poses in the database viewer and save the results.

**Gotcha:** Docking ignores solvent and flexibility of the receptor by default, so treat rigid-receptor poses as a first pass only.

### Recipe 4: Set up a molecular dynamics simulation

Prepare and launch an MD run on a solvated protein-ligand complex.

1. Open the prepared complex and run **Compute > Simulations > Molecular Dynamics**.
2. Choose the force field and solvation model, then assign the simulation box.
3. Set equilibration and production lengths and the thermostat.
4. Start the run and monitor progress from the simulation panel.

**Gotcha:** A complex that was not protonated in Structure Preparation will fail force field typing before the run begins.

### Recipe 5: Analyze ligand interactions in a binding site

Map hydrogen bonds and contacts between a docked ligand and the receptor.

1. Open the receptor-ligand complex in the MOE viewer.
2. Use **Compute > Interactions > Ligand Interactions** on the selected ligand.
3. Review the interaction diagram and the residue contact list.
4. Export the interaction summary or a 2D diagram for reporting.

**Gotcha:** Interaction detection depends on the protonation and tautomer states, so recheck them if hydrogen bonds look wrong.

### Recipe 6: Run a conformational search on a small molecule

Generate low-energy conformers for a ligand before modeling.

1. Load the molecule and open **Compute > Conformations > Conformational Search**.
2. Pick the search method and the energy window.
3. Set the maximum number of conformers and run the search.
4. Save the conformer database and inspect the energy distribution.

**Gotcha:** The conformer count can grow quickly on flexible chains, so cap it before running to avoid multi-hour searches.

## FAQ

### How does MOE handle pharmacophore features across different ligand classes?

Pharmacophore elucidation in MOE clusters features across the active set and produces candidate queries, letting you pick a model that covers the most diverse actives rather than a single scaffold.

### Can MOE docking use a flexible receptor?

Standard docking assumes a rigid receptor. Receptor flexibility is handled through separate ensemble or induced-fit approaches that require additional setup beyond the default docking panel.

### What file formats can I import for ligands and proteins?
​
MOE reads PDB, SDF, MOL2, and its native `.moe` and `.mdb` formats. Databases built in MOE use `.mdb`, and you can convert or merge entries through the Database tools.

### Where does MOE store simulation and docking output?

Results land in the working directory or the database you specify in each panel. Check the output path in the run dialog before starting long jobs so results do not overwrite earlier runs.

## Notes

Chemical Computing Group and MOE are trademarks of the Chemical Computing Group. Windows is a trademark of Microsoft Corporation. Feature names, menu paths, and dialogs referenced here reflect recent MOE releases and may differ slightly between versions.

<!-- m:366e1ab291 -->
