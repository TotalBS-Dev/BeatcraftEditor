
## Common names
app-name = Beatcraft Editor

color-note = Color note
bomb-note = Bomb
obstacle = Obstacle
chain-note = Chain note
arc = Arc
obstacle-text = Wall text

editor = Editor
    .plural = Editors

environment = Environment
beatmap = Beatmap
note = Note
saber = Saber
lightshow = Lightshow

environment-editor = { environment } { editor }
beatmap-editor = { beatmap } { editor }
note-editor = { note } { editor }
saber-editor = { saber } { editor }
lightshow-editor = { lightshow } { editor }

open = Open
close = Close
cancel = Cancel


## Menu bar
label-menubar-file = File
label-menubar-edit = Edit
label-menubar-view = View
label-menubar-git = Git
label-menubar-help = Help

## Menu bar - File --------------------------------
menu-file-menu = Menu
## ----------------------
menu-file-new = New
menu-file-open = Open{"\u2026"}
menu-file-recents = Recent Projects
menu-file-close-project = Close Project
## ----------------------
menu-file-settings = Settings{"\u2026"}
menu-file-save-all = Save All
## ----------------------
menu-file-export = Export
## ----------------------
menu-file-exit = Exit

## Menu bar - Edit --------------------------------
menu-edit-undo = Undo
menu-edit-redo = Redo
## ----------------------
menu-edit-copy = Copy
menu-edit-cut = Cut
menu-edit-paste = Paste
menu-edit-delete = Delete
menu-edit-select-all = Select All
## ----------------------
menu-edit-templates = Templates
menu-edit-bookmarks = Bookmarks

## Menu bar - View --------------------------------
menu-view-tool-windows = Tool Windows
menu-view-appearance = Appearance
## ----------------------
menu-view-vertices = Show Vertices
menu-view-wireframe = Show Wireframe
menu-view-grid = Show Grid
menu-view-render-style = Render Style
## ----------------------
menu-view-font = Font

## Menu bar - Git ---------------------------------
menu-git-commit = Commit
menu-git-push = Push
menu-git-update = Update Project
menu-git-pull = Pull
## ----------------------
menu-git-merge = Merge{"\u2026"}
menu-git-rebase = Rebase{"\u2026"}
## ----------------------
menu-git-branches = Branches{"\u2026"}
menu-git-new-branch = New Branch{"\u2026"}
menu-git-new-tag = New Tag{"\u2026"}
menu-git-reset-head = Reset HEAD{"\u2026"}
## ----------------------
menu-git-show-log = Show Git Log
## ----------------------
menu-git-github = GitHub

## Menu bar - Help --------------------------------
menu-help-help = Help
menu-help-getting-started = Getting Started
## ----------------------
menu-help-submit-bug-report = Submit a Bug Report
## ----------------------
menu-help-about = About

## Main menu
main-menu-recent-projects = Recent Projects
    .none = No Recent Projects
main-menu-backdrop = Animated background

## Open links
link-prompt-title = Open this link in the browser?
link-prompt-copy = Copy link

## Settings
settings-keybinds = { keybinds }
settings-language = Language
settings-about = About


## Notifications
notification-screenshot = Took screenshot
notification-screenshot-save = Save screenshot
notification-screenshot-copy = Copy to clipboard

## Layout sections
section-camera-controls = Camera Controls

## Mesh
mesh-overview-section-viewport = Viewport
mesh-overview-section-meshes = Meshes
mesh-overview-section-mirror = Mirror
mesh-overview-section-placements = Placements
mesh-overview-section-spectrogram-and-fog = Spectrogram & Fog Heights

## Keybinds
keybinds = Keybinds

keybinds-sequence-timeout = Sequence timeout
    .description = How long after pressing a key that a sequence assumes no more input is coming and fires

keygroup-general = Global
    .general = General
    .camera = Camera
    .visuals = Visuals
keygroup-mesh = Mesh Editing
    .visuals = Visuals
    .parts = Parts & Components
    .geometry = Geometry
keygroup-beatmap = Beatmap Editing
    .tools = Beatmap editor tools
    .playback = Playback
    .placement = Placement & Grid
    .note-type = Note type
    .note-color = Note color
    .cut-direction = Cut direction
keygroup-debug = Debug
    .general = General
    .visuals = Visuals

key-save = Save
    .description = Saves the current project
key-undo = Undo
    .description = Undoes the most recent change
key-redo = Redo
    .description = Redoes the most recently undone change
key-copy = Copy
    .description = Copies the current selection to the clipboard
key-cut = Cut
    .description = Cuts the current selection into the clipboard
key-paste = Paset
    .description = Pastes from the clipboard, overwriting any selection
key-delete = Delete
    .description = Deletes anything that is selected
key-deselect = Deselect
    .description = Deselect the current selection
key-select-all = Select All
    .description = Selects all elements
key-screenshot = Screenshot
    .description = Capture the window as an image

key-camera-fly-forward = Fly forward
    .description = Moves the camera forwards
key-camera-fly-backward = Fly backward
    .description = Moves the camera backwards
key-camera-fly-left = Fly left
    .description = Moves the camera left
key-camera-fly-right = Fly right
    .description = Moves the camera right
key-camera-fly-up = Fly up
    .description = Moves the camera up
key-camera-fly-down = Fly down
    .description = Moves the camera down

key-toggle-render-style = Toggle graphics style
    .description = Toggles between basic rendering and post-processed rendering
key-toggle-grid = Toggle grid
    .description = Toggles the world/beat grid
key-toggle-vertices = Toggle vertices
    .description = Toggles visibility of mesh vertices
key-toggle-wireframe = Toggle wireframe
    .description = Toggles visibility of mesh wireframe

key-mesh-cycle-part-backward = Cycle to previous part
    .description = Selects the previous mesh part
key-mesh-cycle-part-forward = Cycle to next part
    .description = Selects the next mesh part
key-mesh-toggle-edit-component = Edit component
    .description = Toggles between editing a mesh part and viewing the full assembly
key-mesh-toggle-assembly-view = Toggle to environment overview
    .description = Jumps back to the overview with all environment meshes visible
key-mesh-add-remove-triangles = Add/Remove triangles
    .description = Creates or destroys triangles from the selected vertices
key-mesh-flip-triangles = Flip triangles
    .description = Flips winding of all selected triangles

key-beatmap-toggle-playback = Toggle playback
    .description = Toggles beatmap playback
key-beatmap-rotate-grid-left = Rotate grid left
    .description = Rotates the placement grid left
key-beatmap-rotate-grid-right = Rotate grid right
    .description = Rotates the placement grid right
key-beatmap-place-object = Place object
    .description = Places the selected object where the mouse is hovered

-beatmap-set-place = Sets the placement object to
key-beatmap-tool-note = Select note tool
    .description = { -beatmap-set-place } `{ color-note }`
key-beatmap-tool-bomb = Select bomb tool
    .description = { -beatmap-set-place } `{ bomb-note }`
key-beatmap-tool-obstacle = Select obstacle tool
    .description = { -beatmap-set-place } `{ obstacle }`
key-beatmap-tool-chain = Select chain note tool
    .description = { -beatmap-set-place } `{ chain-note }`
key-beatmap-tool-arc = Select arc tool
    .description = { -beatmap-set-place } `{ arc }`
key-beatmap-tool-text = Select text tool
    .description = { -beatmap-set-place } `{ obstacle-text }`

key-beatmap-set-note-left = Select left note type
    .description = Sets the color note/chain note/arc type to `left` (red)
key-beatmap-set-note-right = Select right note type
    .description = Sets the color note/chain note/arc type to `right` (blue)

key-beatmap-set-color-default = Select default color
    .description = Sets the object color to `the object's default`
key-beatmap-set-color-rgba = Select RGBA color
    .description = Sets the object color to `chroma RGBA`
key-beatmap-set-color-gradient = Set gradient color
    .description = Sets the object color to `gradient`

key-beatmap-set-cut-dir-ul = Select up-left cut direction
    .description = Sets the note cut direction to `up-left`
key-beatmap-set-cut-dir-u = Select up cut direction
    .description = Sets the note cut direction to `up`
key-beatmap-set-cut-dir-ur = Select up-right cut direction
    .description = Sets the note cut direction to `up-right`
key-beatmap-set-cut-dir-l = Select left cut direction
    .description = Sets the note cut direction to `left`
key-beatmap-set-cut-dir-dot = Select dot cut direction
    .description = Sets the note to be a `dot note`
key-beatmap-set-cut-dir-r = Select right cut direction
    .description = Sets the note cut direction to `right`
key-beatmap-set-cut-dir-dl = Select down down-left cut direction
    .description = Sets the note cut direction to `down-left`
key-beatmap-set-cut-dir-d = Select down cut direction
    .description = Sets the note cut direction to `down`
key-beatmap-set-cut-dir-dr = Select down-right cut direction
    .description = Sets the note cut direction to `down-right`

key-debug-reload-graphics = Reload graphics
    .description = Rebuilds meshes
key-debug-toggle-info = Toggle debug info
    .description = Toggle the debug info overlay












