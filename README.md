# Solara Project Guide

Solara is an AI-powered desktop video suite for macOS and Windows. It turns long livestreams and podcasts into publishable videos, whether the source is one recording or several cameras and separate audio. Creators can export selected clips or turn a storyline into an editable rough cut, then finish it with intros, motion graphics and thumbnails. Those finishing tools also work on their own.

## Product structure

Solara is a suite of creative tools that share one workspace. The core tool is the **project editor**, which turns source footage into an edit. The **Intro**, **Motion** and **Thumbnail** tools can be opened from a project or used on their own.

Each asset type has its own section in the sidebar: **Intros**, **Motion graphics** and **Thumbnails**. A section lists every item of that type, whether it was made inside a project or on its own, and shows which projects use it. Each section also holds the instructions for that type (for example, which motion styles to reach for and what to call out), so workflows and AI guidance stay split by the kind of thing being made. A project references every asset it uses but does not own it: the asset lives in its section and can be reused by other projects.

```
Workspace
├── Projects         one podcast, livestream or set of source files each
│   └── references → intros, motion graphics, thumbnails
├── Intros           every intro, its projects, intro instructions
├── Motion graphics  every overlay, its projects, motion instructions
├── Thumbnails       every thumbnail, its project, thumbnail instructions
├── Library          shared building blocks: logos, music, fonts, saved styles
├── Templates        project rules (hook, midroll slot, intro, outputs)
└── Brand kit        colors, fonts, logos — applied by every tool
```

The home screen offers four starting points: **New project**, **New thumbnail**, **New motion graphic** and **New intro**.

## Tools

### 1. Projects
A project holds one podcast, livestream or set of source materials (multiple cameras, separate audio, B-roll). It stores the transcript, sync offsets, storyline, edits, linked assets and export settings in a versioned SQLite project file. Original footage stays on disk.

### 2. Prepare
Import, sync and transcribe. Align recordings on a shared clock using source timecode when available or matching audio, and let creators nudge sync manually. Transcribe with speaker labels and jump from any transcript passage to the matching footage.

### 3. Edit
Build a storyline: a suggested hook and ordered story beats, each linked to source clips and time ranges. From there, either:
- **Export clips** — selected moments as a batch, including vertical Shorts with auto-reframing, or
- **Edit a rough cut** — open the storyline as a multitrack sequence (video, audio, music, overlays). The AI can assemble and revise the cut; creators review and undo each AI edit, trim clips, switch camera angles and adjust overlays.

### 4. Templates
Reusable project rules: intended audience, what makes a good cut, hook length, how to open the video, where calls to action go (for example, a midroll ad slot after the first segment that delivers on the hook), which intro and overlay styles to use, and which outputs to export.

### 5. Library
A workspace-wide asset library: logos, sound effects, music beds, fonts, saved motion styles, intro styles, thumbnail styles and templates. It opens as a drawer in every tool. Each asset shows where it is used; editing a shared asset or style updates every project that uses it on its next render.

### 6. Motion editor
Creates 2D, 2.5D and 3D overlays — lower-thirds, stat callouts, quote cards, chapter titles, sponsor bumpers, subscribe nudges, end screens — in the workspace's saved styles. Creators can reuse a style, tweak one, or describe a new graphic and save it as a style.
- **Linked to a project:** Solara scans the transcript for names, numbers, companies and key claims and auto-fills suggested overlays at the right moments, using the saved styles. Suggestions go through the same accept/skip review as AI edits.
- **Standalone:** starts blank; pick a style or describe a graphic. The result is saved to the library.

### 7. Thumbnail creator
Builds 1280×720 thumbnails with a subject cut-out, short bold text, brand badge and several variants side by side, plus a small-size preview of how it reads in a feed.
- **Linked:** suggests expressive frames from the episode (for example, the hook moment) and title ideas from the storyline.
- **Standalone:** starts from an uploaded photo, a prompt or a library style.

### 8. Intro creator
Two kinds of intro:
- **Episode cold open** (linked) — a fast montage of the guest's strongest lines over a building music bed, ending on a title card, in the style popular on long-form interview channels. Solara suggests and ranks quotes from the transcript; the creator includes, removes and reorders them, and cuts snap to music hits.
- **Channel intro** (standalone) — a reusable logo sting or title sequence used across every episode.

### 9. Export
Render the long-form edit, Shorts and audio-only versions in one batch. Pre-flight checks run before rendering: loudness, caption accuracy, hook length, gaps or black frames, brand-term spelling and music licensing. Standalone tools export their own outputs (PNG thumbnails, intro and overlay video files with transparency).

## How the tools connect

- **Shared backbone.** The transcript and storyline are the shared data every tool reads when linked to a project. That is what makes auto-fill possible: intros pull quotes, motion pulls names and stats, thumbnails pull frames and titles, and the editor places the template's midroll slot.
- **Assets, not embedded copies.** Intros, motion graphics and thumbnails are documents with their own files. A project references them and places them on its timeline. They re-render when their inputs change (brand kit, style, linked text).
- **Linking is optional.** Any standalone document can be linked to a project later to gain auto-fill, or unlinked and kept as a reusable asset.
- **One review pattern.** Every AI change — edits, auto-filled overlays, suggested quotes — appears as a reviewable suggestion with before/after and accept/undo. Nothing the AI generates is applied silently.

## Proposed tech stack

- **Desktop app.** Use a Rust workspace with GPUI for the interface and a shared editing engine for timestamp mapping, sequences, and undoable edit commands. Preview and export read the same sequence. The engine validates AI-generated edits against source ranges before applying them. [GPUI documentation](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md)
- **Media and storage.** Use FFmpeg and ffprobe to inspect footage, extract audio, generate preview proxies, and render exports. Run media jobs off the UI thread. Keep original footage on disk and save transcripts, sync offsets, and edits in a versioned SQLite project file. Review the FFmpeg build and codec choices before bundling. [FFmpeg documentation](https://www.ffmpeg.org/documentation.html), [FFmpeg licensing](https://www.ffmpeg.org/legal.html), [SQLite](https://sqlite.org/about.html)
- **Graphics and motion.** Keep cutting and joining in FFmpeg. Render intros, overlays and thumbnails through an overlay-renderer interface so the implementation can change. Start with Remotion (React templates, with `@remotion/three` for 3D and still rendering for thumbnails): render each overlay as a short clip with transparency and composite it with FFmpeg. Remotion is free for individuals and companies of up to 3 people; larger companies need a Company License. Confirm licensing for shipping it inside a commercial app before committing. Because Remotion's live preview can't run inside GPUI, the editor previews pre-rendered overlays. If bundle size, render cost or preview mismatch becomes a problem, swap in a native renderer (for example, Lottie templates drawn with ThorVG). [Remotion](https://www.remotion.dev/docs/), [Remotion license](https://www.remotion.dev/docs/license), [ThorVG](https://www.thorvg.org/)
- **AI processing.** Start with hosted transcription and a language model for storylines and timeline edits. Let users start processing in the app through a Solara plan or link an existing provider subscription where the provider supports third-party access. Show what audio or transcript text will leave the device before processing. Evaluate whisper.cpp for on-device transcription. [whisper.cpp](https://github.com/ggml-org/whisper.cpp)
- **Automation.** Expose the same transcription, alignment, storyline, and export jobs through an optional local MCP server. External clients can submit jobs and check their progress. [MCP tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools)

## Accounts and releases

Use Supabase Auth for Google sign-in in the system browser and one-time codes by email. Keep project files local and use the account for hosted processing and license access. Later, Stripe Checkout can support a subscription, a one-time license, or both. Ship signed installers and automatic updates on both platforms, with macOS notarization. Evaluate Velopack for packaging and updates. [Supabase Google sign-in](https://supabase.com/docs/guides/auth/social-sign-in/auth-google), [Supabase email sign-in](https://supabase.com/docs/guides/auth/auth-email-passwordless), [Stripe Checkout](https://docs.stripe.com/payments/checkout), [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution), [Velopack](https://docs.velopack.io/packaging/signing)

## Visual direction

Take cues from the ChatGPT desktop app’s neutral light and dark palettes, understated sans-serif type, and simple line icons. Give Solara its own icon set and workspace layout. A sidebar, always present and collapsible to icons, groups Home and Projects, then the asset sections, then Library, Templates and Brand kit. A home screen offers the four starting points. Inside a project, a mode bar switches between Prepare, Edit, Intro, Motion, Thumbnail and Export, and the library opens as a drawer from any mode. The editor has a transcript and storyline panel, a video preview, a timeline beneath it, and a Polish panel for intros, overlays, captions, music and end screens. Design mockups and a clickable prototype: [Solara workflow designs](https://claude.ai/artifact/1aieQnJKeQpyHnxTfZqRKV).

- **Motion.** Animate anything that opens, closes or changes layout, such as the sidebar expanding or collapsing, the library drawer, panels and mode switches. Keep transitions short (about 150–250 ms) and eased, and never snap a layout change into place.
- **Few borders.** Separate areas with background tone and spacing, not outlines: the top bar and sidebar form one frame around a lighter page, and panels and cards are tinted fills.
- **Compact by default.** Start with the compressed layout, such as the sidebar collapsed to icons, and let creators expand it. Light and dark mode follow the system until the creator picks one with the switcher at the bottom of the sidebar.
- **Window chrome.** There is no OS title bar. Like the Claude desktop app, Solara draws one top bar across the whole window that holds the window controls alongside its own buttons and information: the macOS traffic lights at the top left (on Windows, Solara's own minimize, maximize and close buttons at the top right), then navigation such as the sidebar toggle or back button, the page or project name and status, the project mode bar in the centre, and actions such as the library toggle on the right. The empty parts of the bar drag the window.

## Release plan

1. **Core editor (tools 1–3).** Prove smooth playback, scrubbing and sync on both platforms with a long two-camera recording and separate audio. Then ship import, sync, transcription, storyline review and clip export. Build AI-assisted multitrack editing on that project format next.
2. **Templates, library and export (tools 4, 5, 9).** Cheap to build, and they make every later tool better.
3. **Thumbnail and intro creators (tools 7, 8).** Self-contained, high-value, and usable standalone. The thumbnail creator could ship first as its own entry point.
4. **Motion editor with auto-fill (tool 6).** The largest piece; depends on the library, templates and overlay renderer. Ship 2D and 2.5D styles first, then true 3D.

## Repository layout

- [`apps/desktop/`](apps/desktop/) contains the GPUI desktop app and is the default Cargo workspace member.
- `crates/` is for shared Rust libraries, such as the editing engine, local SQLite project storage and the overlay-renderer interface.
- `services/` is for deployable backend projects, such as an API or processing worker.
- `db/` is for hosted database schemas and migrations.

Add Rust packages to the root `Cargo.toml` as they are introduced so they share the workspace lockfile. Backend and database projects can use their own tooling in their respective directories.

## Run the desktop app

Install Rust through `rustup`. The workspace selects the Rust version in `rust-toolchain.toml` and uses GPUI 0.2.2.

- **macOS:** Install Xcode and select it as the active developer directory. This starter uses GPUI’s runtime Metal shader compilation.
- **Windows:** Install Visual Studio Build Tools with the Desktop development with C++ workload and a Windows SDK. Use the MSVC Rust toolchain. GPUI release builds also use `fxc.exe` from the Windows SDK.

From the workspace root, run:

```sh
cargo run --locked -p solara-desktop
```

Run `cargo fmt --all --check` and `cargo clippy --locked --workspace --all-targets -- -D warnings` to check local changes.
