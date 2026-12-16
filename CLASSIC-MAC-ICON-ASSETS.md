# Classic Macintosh icon resources

The Finder prototype uses a small downsampled XPM resource set derived from
the Classic Mac icon collection by Thomas Reed:

<https://github.com/thomasareed/Classic-Mac-icons>

The source PNGs are 2000×2000. NuWM currently converts the selected images to
32×32 XPM resources so the X11 client can display them through a QuickDraw-like
bitmap path. The resources are intentionally small and pixel-authored rather
than runtime-scaled vector artwork.

Current mappings:

- Control Panels → Font suitcase
- Extensions → Floppy
- Utilities → MacPaint
- System Folder → Classic Mac
- Trash → Trash

Before distributing these resources, confirm the upstream project's preferred
licensing/attribution terms; the source repository does not currently include a
license file.
