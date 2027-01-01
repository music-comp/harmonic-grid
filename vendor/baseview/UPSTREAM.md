# Baseview 0.3.7

Source is the official crates.io `baseview` 0.3.7 package, checksum
`398beed857a4f7300a2b0c35d968768a5bfdb3264c12c166d478f9d728c6db5c`.
The package manifest and supplied MIT and Apache licenses are retained.
Registry cache markers are excluded.

The shared Cargo patch changes two source files on macOS.

- AppKit view deallocation finds the Baseview class directly derived from
  NSView, releases its inner state once and dispatches deallocation directly
  to NSView. It disposes only that class, and only if no registered host
  subclass still depends on it. A host-retained subclass keeps its
  superclass registered for the remaining runtime lifetime.
- The ignored key-down, key-up and modifier-change fallbacks dispatch directly
  to NSView. Looking up the receiver's dynamic superclass can re-enter the
  inherited Baseview method when a host installs a subclass.

The native product checkers exercise normal teardown, registered and
installed host subclasses, keyboard dispatch and autorelease draining.
No host-owned class is disposed by Baseview. The preview and Notes products
share this patch.
