<h1 align="center">Liquid Studio 2026 - Glassmorphism UI Toolkit for Windows 10/11</h1>

<p align="center"><i>Liquid Studio 2026 is a component library and design tool for building acrylic, glass-style interfaces in .NET desktop applications. It gives Windows developers a visual editor for theme tokens alongside production-ready XAML controls, so the same panel you tweak on screen becomes the markup you ship.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7e57c2?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Liquid Studio 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://l4ke-light.github.io/liquid-studio-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Liquid Studio 2026

Liquid Studio 2026 is a glassmorphism UI component library and companion editor for Windows desktop development, published by the Liquid Studio project. Unlike general-purpose XAML control suites that treat blur and translucency as an afterthought, it is built around acrylic surfaces from the ground up, and unlike hand-rolled blur effects scattered through a codebase, it keeps every visual decision in an editable theme file. The result is a toolkit where the frosted panel, the transition timing, and the color ramp are all first-class objects rather than copy-pasted snippets.

The program was built for developers shipping WPF and WinUI desktop apps on Windows 10 and 11, where acrylic materials are native to the OS but awkward to reproduce consistently by hand. It reads and writes XAML resource dictionaries, exports theme token files, and previews components in a live canvas that mirrors how they will render inside a real window. On a typical machine it sits alongside Visual Studio rather than replacing it: you design and tune in Liquid Studio 2026, then drop the exported dictionary into your existing solution.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 version 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | DirectX 12 capable, 2 GB VRAM |
| Storage | 700 MB free space | 2 GB free space on an SSD |
| Runtime | .NET 8 Desktop Runtime | .NET 8 SDK with Visual Studio 2022 |

## What It Does

* Renders acrylic blur panels that sample the desktop or parent window behind them and stay sharp on high-DPI displays.
* Exports selected components and theme tokens as XAML resource dictionaries ready to merge into a WPF or WinUI project.
* Edits color, elevation, corner radius, and opacity tokens in a live theme editor with instant preview across every open component.
* Animates panel entry, exit, and state changes using adjustable easing curves and duration values stored in the theme file.
* Previews components at multiple DPI scales and light or dark mode side by side before export.
* Validates exported XAML against common resource key collisions and missing brush references.
* Packages a starter theme, fonts, and sample window into a single folder you can open directly in Visual Studio.

## Why It's Useful

Getting acrylic right by hand is tedious. The Windows composition APIs that produce real blur are spread across several namespaces, behave differently between WPF and WinUI, and fall back to flat gray when the hardware or OS build does not cooperate. Liquid Studio 2026 wraps those paths in components that already handle the fallbacks, so a panel that looks like frosted glass on Windows 11 still renders as a sensible solid surface on an older machine instead of turning into a transparent mess.

Theme drift is the other quiet problem. A team ships a dark mode, then a light mode, then a high-contrast pass, and suddenly the corner radii and shadow depths no longer match because each was tuned in a different file. Keeping tokens in one editable place means a change to the surface elevation propagates to every component that uses it, and the export step writes that single source of truth into the app.

It also shortens the gap between design and markup. Instead of screenshotting a mockup and guessing at blur radius and tint, you adjust the live preview until it matches, then copy the generated XAML. For solo developers and small teams without a dedicated design system engineer, that saves the part of the process where intent gets lost in translation.

## Getting Started

1. Download the installer from the releases page and run it, accepting the .NET 8 Desktop Runtime prompt if it appears.
2. Launch Liquid Studio 2026 from the Start menu; the welcome screen offers a sample project or a blank theme.
3. Open Settings > Appearance and choose Dark, Light, or Follow system so the editor canvas matches your target.
4. Select the Acrylic Panel component in the left palette, drag it onto the canvas, and adjust its tint and blur radius in the inspector on the right.
5. Press Export, choose XAML Resource Dictionary, and save the file into your project's Themes folder.
6. Add a ResourceDictionary merge entry in App.xaml pointing at the exported file, then run your app to confirm the panel appears.

## Common Tasks

**Build a frosted sidebar for a WPF window.** Add a Grid with two columns on the canvas, drop an Acrylic Panel into the left column, and set its material to Mica Alt in the inspector. Export the dictionary and merge it into App.xaml, then reference the panel style by key in your window markup.

**Create a matching light and dark theme.** Open the Theme Editor and switch the token set to Paired, which shows both modes in split preview. Adjust the surface and text tokens once, and the editor writes both ResourceDictionary variants on export.

**Tune a transition that feels too slow.** Select any component and open the Motion tab in the inspector, where the entry and exit durations are listed as editable tokens. Lower the duration value and the preview replays the animation immediately so you can compare timings.

**Check how a panel behaves without GPU blur.** Toggle Settings > Preview > Simulate fallback to see the solid-surface rendering the library uses when composition blur is unavailable. Adjust the fallback tint until it reads well against your window background.

## FAQ

### Can I use the exported XAML without the editor installed?
Yes. The exported resource dictionary and component styles are plain XAML with no runtime dependency on Liquid Studio 2026, so build machines and end users never need the design tool.

### Does it support WinUI 3 as well as WPF?
Both are supported targets. The component palette and theme tokens are shared, but the export dialog asks which framework you are targeting because the underlying composition APIs differ.

### Will my acrylic panels look the same on Windows 10?
Windows 10 supports a reduced form of acrylic, so panels render with a softer blur and a slightly different tint curve. The library detects the OS build and applies a matching fallback profile automatically.

### Can I import an existing ResourceDictionary to edit it?
Yes, use File > Import Theme and point at a dictionary that follows the token naming convention. The editor maps recognized keys into the token panel and lists any keys it could not interpret.

## Notes

Liquid Studio 2026 is a product of the Liquid Studio project. Windows, WPF, WinUI, .NET, and Visual Studio are trademarks of Microsoft Corporation. Acrylic and Mica material names refer to Windows platform features and do not imply endorsement by Microsoft.