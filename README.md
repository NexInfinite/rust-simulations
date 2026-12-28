![GitHub commit activity](https://img.shields.io/github/commit-activity/m/nexinfinite/rust-simulations)
![GitHub language count](https://img.shields.io/github/languages/top/nexinfinite/rust-simulations)
[![AI:R READ](https://img.shields.io/badge/AI-READ-blue?style=flat&logoSize=auto&labelColor=13171f)](https://0rwx.com)

# Rust Simulations

This repository holds simulations and animations I've made in rust using bevy. This project was previously written in MacroQuad and later upgraded to bevy as it was a better fit for the work I am doing. Simulations made in this project are mainly for fun. Once I had written a couple of animations I felt it was necessary to move these to one project. Hopefully in the future this will project will evolve into a framework that allows me to easily simulate things I'd like to research.

# Screenshots

<details>
  <summary>Simulation in Progress</summary>
  <img width="1280" height="720" alt="image" src="https://github.com/user-attachments/assets/bfd6fa5f-e4e4-42db-beb1-6dcd54f630a8" />
</details>
<details>
  <summary>Options Modal</summary>
  <img width="1280" height="720" alt="image" src="https://github.com/user-attachments/assets/f46c7d20-fc88-4b75-85e1-c296be2b7cea" />
</details>


# Licenses
- Font: [JetBrains Mono NerdFont](https://www.jetbrains.com/lp/mono/)


# AI Usage

I've tagged this as "Read" from the [0rwx](https://0rwx.com) framework. This is a passion project, and so I've tried to use as little AI as possible when developing. However, there will inevitably be issues that may require use of LLMs to ease the process. If any of these occur they will be detailed in the section below.  

## Usages of AI:

- Used in copilot reviews
- Used to rework how movement was handled so that entities moved in lock step, not lagging behind. This was done in parallel with Copilot in VSCode. Copilot suggested ideas in some section and wrote a couple functions. As much as I didn't want to use them, the code it wrote was very good. There was little reason to rewrite these.
- Used when migrating over to newer versions of bevy as some documentation changed that I could not figure out. As with the previous point, there was little reason to rewrite as it was just a migration. I did read and understand everything.
- Used for understanding bevy ui and writing some handlers. Bevy, at the time of writing this, is still fairly new and so documentation is lacking. It can be hard to find examples of best practice with bevy ui without using these LLMs.
