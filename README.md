# Rust KMS Graphics Engine

**A low-level graphics engine for building an independent Linux desktop environment using Rust and direct DRM/KMS access.**

Rust KMS Graphics Engine is an experimental graphics infrastructure project written in Rust. Its goal is to provide a standalone graphics foundation for a custom Linux desktop environment, without relying on X11, Wayland, or an existing display compositor.

The engine communicates directly with the Linux kernel's Direct Rendering Manager (DRM) and Kernel Mode Setting (KMS) interfaces.

---

## Project Goals

- Direct communication with Linux DRM/KMS.
- Independent rendering and presentation infrastructure.
- CPU-based graphics rendering with a path toward hardware acceleration.
- Efficient buffer and memory management.
- Advanced text rendering with Unicode and bidirectional text support.
- Multi-surface composition.
- A foundation for a complete custom desktop environment.

## Core Principles

- Written in Rust.
- Direct DRM/KMS integration.
- No X11 dependency.
- No Wayland dependency.
- No external compositor dependency.
- Modular and extensible architecture.
- Explicit resource and buffer lifecycle management.

## Current Features

### Display Backend

- [x] DRM device discovery.
- [x] Connector, encoder, CRTC and plane discovery.
- [x] Display mode selection.
- [x] Dumb buffer creation and mapping.
- [x] Legacy KMS modesetting.
- [x] Atomic modesetting.
- [x] Framebuffer creation.
- [x] Double buffering.
- [x] Display state restoration.

### Rendering Engine

- [x] Engine abstraction.
- [x] Presenter abstraction.
- [x] Canvas rendering API.
- [x] Color and pixel operations.
- [x] Alpha blending.
- [x] Geometric primitives.
- [x] 2D transformations.
- [x] Clipping.
- [x] Dirty region tracking.
- [x] Multiple dirty regions.
- [x] Partial buffer updates.
- [x] Image loading and rendering.
- [x] Image scaling.
- [x] Bilinear image interpolation.

### Text Rendering

- [x] TTF font loading.
- [x] OpenType text shaping with Rustybuzz.
- [x] Basic bidirectional text processing.
- [x] Persian text rendering.
- [x] English text rendering.
- [x] Mixed Persian and English text.
- [x] Basic text layout.
- [x] Basic word wrapping.
- [ ] Complete font fallback integration.
- [ ] Font weight and style selection.
- [ ] Unicode line breaking.
- [ ] Accurate text metrics.
- [ ] Glyph caching.
- [ ] Advanced text alignment.
- [ ] Emoji and color font support.

## Architecture

The project is organized into several major subsystems:

```text
Rust KMS Graphics Engine
│
├── Backend
│   └── DRM/KMS
│       ├── Device Discovery
│       ├── Connector Management
│       ├── CRTC Management
│       ├── Plane Management
│       ├── Buffer Allocation
│       └── Atomic Commit
│
├── Engine
│   ├── Rendering Lifecycle
│   └── Presentation Coordination
│
└── Renderer
    ├── Canvas
    ├── Color
    ├── Shapes
    ├── Transform
    ├── Surface
    ├── Image
    └── Text
        ├── Font
        ├── Font Collection
        ├── BiDi
        ├── Shaping
        ├── Layout
        └── Rasterizer
```

## Technology Stack

| Component | Technology |
|---|---|
| Programming Language | Rust |
| Display Interface | Linux DRM/KMS |
| Text Shaping | Rustybuzz |
| Font Rasterization | Fontdue |
| Font Metadata | ttf-parser |
| Bidirectional Text | unicode-bidi |
| Unicode Segmentation | unicode-segmentation |
| Presentation | DRM Atomic Commit |

## Build

Requirements:

- Linux system with DRM/KMS support.
- Rust toolchain.
- A graphics device exposing a DRM node.
- Appropriate permissions to access the DRM device.

Build the project:

```bash
cargo build
```

For a single-job build without incremental compilation:

```bash
CARGO_INCREMENTAL=0 cargo build -j 1
```

## Development Roadmap

See [ROADMAP.md](ROADMAP.md) for the complete development plan.

The long-term roadmap includes:

1. Complete the graphics and text foundation.
2. Implement memory and buffer management.
3. Implement surface and layer management.
4. Build an independent compositor.
5. Implement input management.
6. Build the window management system.
7. Design the desktop IPC protocol.
8. Develop the desktop shell and applications.

## Project Status

**Experimental — Active Development**

The DRM/KMS backend, rendering foundation, image support, and basic multilingual text rendering have been implemented and tested.

The project is not yet a complete desktop environment and is not intended for production use at this stage.

## Long-Term Vision

The ultimate goal is to build an independent Linux desktop environment with its own:

- Graphics infrastructure.
- Compositor.
- Display and window management system.
- Input management.
- Desktop shell.
- Native applications.

The project aims to build these components from the ground up on top of Linux kernel interfaces.

## License

License: To be determined.