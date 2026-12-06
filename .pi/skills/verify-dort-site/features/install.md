# Install Dort

## Sub-features

Install script, Homebrew and Cargo tabs. Copy with confirmation or manual copy instructions.

## How to get to it (user POV)

Open `/`, choose **Install Dort**, then choose an installation method. Select **Copy**.

## Driving it with Playwright

From `website/`, run `npm test -- --grep 'copies each|narrow touch'`. The first test uses the arrow keys to switch tabs and checks each clipboard result. The second uses touch at 320 pixels wide, blocks clipboard access, and checks that the instructions fit and clear when changing tabs.

## Gotchas

Clipboard access requires a secure context. Test on localhost or HTTPS. Read the clipboard without running the install commands.
