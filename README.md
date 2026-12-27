<h1 align="center">Nuke X 16 - Node-Based VFX Compositing Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Nuke X 16 - node-based compositing, deep image pipeline, 3D workspace, VFX finishing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nuke X 16 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Windows Install Guide</h2>

<p align="center">
  <a href="https://michellebansal20.github.io/nuke-x-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user

A freelance VFX compositor who has worked in Nuke X 16 for about four years, mainly on episodic television and short-form commercial finishing. Most days involve plate cleanup, rig removal, and comping CG elements into live action.

## Opening question

> Q: What does a typical day in Nuke X 16 actually look like for you?

It starts in the Node Graph, almost always with Read nodes dropped in and a quick Grade to see what the plate is hiding. From there it is roto, paint, and a lot of channel work. The Clone and RotoPaint tools carry most of my mornings. By afternoon I am usually merging CG passes over the cleaned plate.

## On the workflow
​
> Q: How do you start a project in Nuke X 16?

I set the project frame range and colour space first, then build a small Read and Write template I can reuse. Setting up the Deep Image pipeline early saves pain later, because deep renders from the 3D team slot straight in. I keep the Node Graph labelled and grouped before it grows into spaghetti.

> Q: What happens in the middle of a working session?

It is mostly the Node Graph and Viewer, back and forth. I lean on the Roto and RotoPaint nodes, then a Merge stack with the CG passes. When something breaks I check the DAG and expression links. The 3D workspace helps when I need to judge a camera move against the comp.

> Q: How do you finish and deliver?

I run a final pass in the Viewer with the Write node set to the delivery codec, checking edges at full resolution. Deep files get flattened where the client does not need them. I render out, spot-check a few frames, and hand over the script and renders with clear version naming.

## Hot takes
​
| Topic | Hot take |
|---|---|
| Roto | worth learning early |
| Deep compositing | overrated until the shot demands it |
| Node naming | best kept strict from day one |
| Viewer LUTs | keep them consistent, always |
| 3D workspace | underused, worth the effort |
​
## Closing question

> Q: What would you tell someone starting with Nuke X 16 today?

Name every node and group it as you go. That habit alone will save you hours when a shot comes back six weeks later. And set your project colour space and frame range before you drop a single Read node in.

## Notes

Nuke X is a trademark of Foundry. This page is an independent, unofficial write-up and is not affiliated with or endorsed by the vendor. Behaviour and menus can differ between releases and builds.

<!-- m:7059d11b74 -->

