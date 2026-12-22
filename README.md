<h1 align="center">Codeium Forge - AI Agent Builder for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Codeium Forge - AI coding agents, prompt specs, Windows deployment, agent testing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Codeium Forge on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Install Guide</h2>
​
<p align="center">
  <a href="https://j0yce116.github.io/codeium-forge/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user

A contract developer who spends most days building automation for small businesses. They have used Codeium Forge for about fourteen months, mostly generating and deploying coding agents that screen support tickets, tidy data exports, and patch internal tools.

## Opening question

> Q: What does a normal day with Codeium Forge look like for you?

Most mornings I open the Spec Editor and refine a prompt spec for whatever agent is misbehaving. Then I run it through the Sandbox Runner on a folder of sample inputs, read the trace output, and adjust. Afternoon is usually deployment to a staging machine. It is less dramatic than people expect, more like tending a garden.

## On the workflow

> Q: How do you start a new project in Codeium Forge?
​
Always from a saved spec template, never a blank file. I open the Spec Editor, pick the closest template, and write the goal in one sentence before touching anything else. If the goal line is vague, every downstream field goes vague too. The Template Library has enough starting points that starting cold is just wasted time.

> Q: What happens in the middle of a working session?

Back and forth between the Sandbox Runner and the trace view. I feed it the same five tricky inputs every time, not random ones, so regressions are obvious. When an agent loops or hallucinates a tool call, the step inspector shows exactly which instruction caused it. Nine times out of ten it is a malformed constraint.

> Q: How do you finish and deliver an agent?

I run the full test suite in the Sandbox Runner one last time, then use the Build and Deploy panel to package the agent with its spec and environment file. I keep the generated manifest next to the deployment so whoever inherits it can see what prompt version shipped. Handover is boring when the manifest is honest.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| Prompt length | shorter beats clever |
| Templates | worth learning early |
| Auto tools | best kept at defaults |
| Sandbox tests | never skip them |
| Trace logs | read before rewriting |

## Closing question

> Q: What would you tell someone starting with Codeium Forge today?

Pin your first spec in the Version Panel before you run anything. It sounds trivial, but every agent I have had to rescue had no baseline to compare against. Versioning from day one turns debugging into a diff instead of an archaeology dig.

## Notes

Codeium Forge is a product of Exafunction, Inc. Windows is a trademark of Microsoft Corporation. This page reflects one user's experience and does not represent the vendor.

<!-- m:c43396e1d4 -->

