# Desktop icon perches

On Windows, `DesktopMonitor` uses the public Microsoft UI Automation (UIA) tree
for Explorer's `SHELLDLL_DefView` / `SysListView32` desktop view. It reads list
item bounding rectangles and runtime IDs from it. It never reads desktop labels,
file paths, shortcut contents, or remote process memory, and it does not send
input or alter icon positions.

The provider runs UIA on a dedicated MTA worker because Explorer/UIA calls can
stall. The application thread clones a cached snapshot of at most 128 icons;
UIA filters to list items before applying that cap. Snapshots contain opaque
high-bit IDs and physical-pixel rectangles. Failed UIA reads clear the cache,
and snapshots older than three seconds are treated as empty so Explorer stalls
cannot leave ghost perches. Setting the provider disabled clears its cache and
stops further UIA polling. Drop signals
the worker to exit without blocking the UI thread on a potentially hung COM call.

Geometry outside 32–512 physical pixels per edge, non-finite/invalid rectangles, and
rectangles outside visible monitor work areas are discarded or clipped. Icons
are inserted at the bottom of `World.windows` so normal windows occlude them in
the existing bottom-to-top stacking order.

The upper bound accommodates high-DPI icons and their labels (a normal item
was measured at 150 by 157 physical pixels at 200%). The item-count cap and
desktop-host/list-item filters remain independent of this geometry allowance.

## Kinds of icons

`World::icons` tells which icon is the recycle bin, which are folders, which are
programs, and how many items the bin holds. A second detached worker
(`desktop_kinds.rs`) asks Explorer's desktop folder view (`IShellWindows`,
`IFolderView`) about every two seconds. Per item it reads:

- its position in the view, to find the UIA rectangle that contains it;
- the folder, link and stream attribute bits, and whether it is the recycle bin;
- for an item that is no link and no folder, `System.PerceivedType` (a number),
  to tell an application file.

Every shortcut counts as a program: telling a shortcut to a folder or document
apart would need its target. A zip file is not a folder. The number of items in
the bin comes from `SHQueryRecycleBinW`, at most every five seconds and only
while the bin lies on the desktop. Names, paths, shortcut targets and file
contents are never read or logged. A failure, an old answer or a disabled
provider means "unknown" (`IconFacts::default()`).

QA: `claude-mascot --desktop-probe` prints the icon rectangles and, under
`icon_kinds`, counts per kind, the number of bin items and how many classified
items matched no rectangle. Do not log UIA names, paths, or element properties.

Occupied icon supports are also checked against the current stacking order.
Alt+Tab can leave the UIA rectangle cached while another window hides it: only
the occupied point's visibility matters, so exposed icons survive a focus change.
Hidden or deleted supports release the pet from its actual position under gravity;
manual sit/sleep resumes after landing. Ordinary window-top supports keep their
existing behavior. This validation also runs for a social scene on an icon.
