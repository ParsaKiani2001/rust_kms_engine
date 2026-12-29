# Rust KMS Graphics Engine — Roadmap

This document defines the implementation roadmap for building an independent Linux desktop graphics infrastructure using Rust and direct DRM/KMS access.

Project constraint: no X11, no Wayland, and no pre-existing compositor.

---

## Phase 1 — Graphics Foundation

**Status: In Progress**

### 1.1 DRM/KMS Backend

- [x] DRM device discovery.
- [x] Connector discovery.
- [x] Encoder and CRTC discovery.
- [x] Primary plane discovery.
- [x] Display mode selection.
- [x] Dumb buffer allocation.
- [x] Framebuffer creation.
- [x] Legacy modesetting.
- [x] Atomic modesetting.
- [x] Double buffering.
- [x] Display state restoration.

### 1.2 Rendering Core

- [x] Engine abstraction.
- [x] Presenter abstraction.
- [x] Canvas.
- [x] Color management.
- [x] Pixel blending.
- [x] Geometric primitives.
- [x] Clipping.
- [x] Transformations.
- [x] Dirty region tracking.
- [x] Partial rendering.
- [ ] Rendering API cleanup.
- [ ] Renderer benchmarks.

### 1.3 Image System

- [x] Image loading.
- [x] Pixel access.
- [x] Image drawing.
- [x] Nearest-neighbor scaling.
- [x] Bilinear scaling.
- [ ] Image format expansion.
- [ ] Image cache.
- [ ] Optimized image compositing.

### 1.4 Text Engine

**Status: In Progress**

- [x] Font loading.
- [x] OpenType shaping.
- [x] Persian support.
- [x] English support.
- [x] Mixed RTL/LTR rendering.
- [x] Basic text layout.
- [x] Basic word wrapping.
- [ ] Font fallback.
- [ ] Font weight and style.
- [ ] Unicode line breaking.
- [ ] Accurate glyph metrics.
- [ ] Glyph cache.
- [ ] Horizontal text alignment.
- [ ] Vertical text alignment.
- [ ] Text clipping.
- [ ] Emoji and color fonts.
- [ ] Text rendering optimization.

**Phase 1 Exit Criteria**

- Stable display initialization.
- Reliable presentation and buffer synchronization.
- Correct multilingual text rendering.
- Complete image and text APIs.
- Performance benchmarks.
- Automated or repeatable rendering tests.

---

## Phase 2 — Memory and Buffer Infrastructure

**Status: Planned**

### 2.1 Memory Management

- [ ] Define memory ownership rules.
- [ ] Design allocation interfaces.
- [ ] Implement allocation tracking.
- [ ] Implement resource lifetime management.
- [ ] Implement reusable memory pools.
- [ ] Implement memory diagnostics.

### 2.2 Buffer Management

- [ ] Buffer abstraction.
- [ ] Front/back buffer lifecycle.
- [ ] Buffer synchronization.
- [ ] Buffer reuse.
- [ ] Buffer format metadata.
- [ ] Buffer ownership and release.
- [ ] Multiple buffer support.
- [ ] Scanout buffer management.

### 2.3 Surface Memory

- [ ] Surface-owned storage.
- [ ] Surface resize handling.
- [ ] Surface destruction.
- [ ] Memory accounting.
- [ ] Allocation failure handling.

**Phase 2 Exit Criteria**

- Explicit and reliable buffer ownership.
- Predictable allocation and release.
- No stale buffer access.
- Stable buffer lifecycle under repeated rendering.

---

## Phase 3 — Surface and Layer Infrastructure

**Status: Planned**

### 3.1 Surface Manager

- [ ] Surface abstraction.
- [ ] Surface creation.
- [ ] Surface destruction.
- [ ] Surface resizing.
- [ ] Surface positioning.
- [ ] Surface visibility.
- [ ] Surface damage tracking.
- [ ] Surface z-order.

### 3.2 Layer Manager

- [ ] Layer abstraction.
- [ ] Layer ordering.
- [ ] Layer visibility.
- [ ] Layer clipping.
- [ ] Layer transformations.
- [ ] Layer invalidation.
- [ ] Layer-to-surface association.

### 3.3 Composition Preparation

- [ ] Composition scene representation.
- [ ] Damage propagation.
- [ ] Occlusion analysis.
- [ ] Composition scheduling.

**Phase 3 Exit Criteria**

- Multiple independent surfaces.
- Correct positioning and visibility.
- Stable layer ordering.
- Reliable damage propagation.

---

## Phase 4 — Compositor

**Status: Planned**

### 4.1 CPU Compositor

- [ ] Composition pipeline.
- [ ] Multiple surface composition.
- [ ] Alpha compositing.
- [ ] Clipping and transforms.
- [ ] Damage-based composition.
- [ ] Frame scheduling.
- [ ] Frame synchronization.

### 4.2 Advanced Composition

- [ ] Transparency.
- [ ] Shadows.
- [ ] Rounded corners.
- [ ] Effects pipeline.
- [ ] Occlusion optimization.
- [ ] Composition profiling.

### 4.3 Hardware Acceleration

- [ ] Evaluate DRM plane composition.
- [ ] Evaluate GPU rendering interfaces.
- [ ] Design optional accelerated backend.
- [ ] Preserve CPU fallback.

**Phase 4 Exit Criteria**

- Multiple surfaces can be composed into one display frame.
- Partial updates work correctly.
- Composition is stable under continuous updates.

---

## Phase 5 — Input Management

**Status: Planned**

### 5.1 Input Backend

- [ ] Linux input device discovery.
- [ ] Keyboard event handling.
- [ ] Mouse event handling.
- [ ] Touchscreen event handling.
- [ ] Input device lifecycle.

### 5.2 Input Processing

- [ ] Key mapping.
- [ ] Modifier state.
- [ ] Key repeat.
- [ ] Pointer movement.
- [ ] Mouse buttons.
- [ ] Scroll events.
- [ ] Focus routing.
- [ ] Input event queue.

### 5.3 Input Integration

- [ ] Surface hit testing.
- [ ] Focus management.
- [ ] Pointer capture.
- [ ] Window input routing.

**Phase 5 Exit Criteria**

- Keyboard and pointer input can be routed to the correct surface.

---

## Phase 6 — Window Management System

**Status: Planned**

- [ ] Window abstraction.
- [ ] Window creation and destruction.
- [ ] Window positioning.
- [ ] Window resizing.
- [ ] Window focus.
- [ ] Window stacking.
- [ ] Minimize and maximize.
- [ ] Window decorations.
- [ ] Drag and resize interactions.
- [ ] Multi-window management.

**Phase 6 Exit Criteria**

- Multiple interactive windows can coexist.
- Window focus and input routing work correctly.

---

## Phase 7 — IPC and Application API

**Status: Planned**

- [ ] Define desktop IPC protocol.
- [ ] Define client/server message format.
- [ ] Design application connection lifecycle.
- [ ] Surface creation requests.
- [ ] Surface update requests.
- [ ] Input event delivery.
- [ ] Window management requests.
- [ ] Client authentication and permissions.
- [ ] Protocol versioning.

**Phase 7 Exit Criteria**

- Independent applications can connect and create surfaces.
- Application input and window requests are handled reliably.

---

## Phase 8 — Desktop Shell

**Status: Planned**

- [ ] Desktop background.
- [ ] Panel.
- [ ] Taskbar.
- [ ] Application launcher.
- [ ] Window switcher.
- [ ] System settings.
- [ ] Notification system.
- [ ] Desktop interaction model.

---

## Phase 9 — Native Applications

**Status: Planned**

- [ ] Terminal.
- [ ] File manager.
- [ ] Settings application.
- [ ] Text editor.
- [ ] System monitor.
- [ ] Application launcher integration.

---

## Phase 10 — System Integration and Optimization

**Status: Planned**

- [ ] Startup and initialization process.
- [ ] Display hotplug handling.
- [ ] Multi-monitor support.
- [ ] Resolution changes.
- [ ] Error recovery.
- [ ] Logging and diagnostics.
- [ ] Memory profiling.
- [ ] Rendering benchmarks.
- [ ] Input latency measurement.
- [ ] Stress testing.
- [ ] Documentation and API stabilization.

---

## Architectural Constraints

- Linux kernel remains the hardware and device interface.
- DRM/KMS is the direct display interface.
- X11 and Wayland are not part of the target architecture.
- The compositor is implemented as part of this project.
- CPU rendering remains available as a fallback.
- Memory ownership and synchronization must be explicit.
- Subsystems should remain modular.

## Development Rule

Each phase should have:

1. A defined interface.
2. A minimal working implementation.
3. Repeatable tests.
4. Performance measurements where relevant.
5. Documentation.
6. A clear completion criterion.

Do not begin a dependent phase until the preceding phase has a stable foundation.