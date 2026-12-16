# Home Aesthetics Hosted QA Calibration

This is a runner plan, not an acceptance result. It must use the exact successful GitHub CI artifact for the fixed product SHA. Do not build locally or substitute a rebuilt package.

## Fixed candidate

- Fixed candidate for the current validation pass: `bc76723720a8c5fe5e86c8dac83ed3ff9216f97a`, hosted CI run `49727662733` success on both OSes.
- Linux artifact `piggy-linux-x86_64`, artifact ID `16967515484`; outer ZIP SHA256 `29668f67e425d8b56cfcc21e2630a686e57cda92b0e09d38243631e872048070`; inner package `piggy-0.1.3-linux-x86_64.tar.gz` SHA256 `a88c0d007e80c5911dd74b51494be6763ade41cc03a7b40a413efddb2bb877eb`.
- Older candidate `57d2e53c680580e2ebc0a06bc0a9914494784f39` remains a diagnostic-only reference; its artifact and scene-binary hashes are recorded in its run artifacts, not reused for this pass.
- The QA workflow is manual and checks the product CI run conclusion, expected source SHA, Linux job conclusion and downloaded archive digest before launch.

## First hosted calibration pass

1. Run the workflow in `calibrate` mode with a fresh isolated save. Verify the actual client window dimensions and absolute screen origin; the old package used 1152×756 at `(384,169)`.
2. Use real mouse input on the visible room-header button at the historical `(144,43)` candidate position. Capture the open menu and visually record the centers of the 3×3 scene choices plus the two style choices. The source order is Loft, ParlorOne, ParlorTwo / ParlorThree, Upstairs, Basement / Porch, Garden, Riverside. Do not assume old menu option positions until the capture confirms them.
3. Use old route points only as initial candidates from the exact 1152×756 reference run: front portal `(520,560)`; left exterior stair `(324,553)`; right exterior stair `(653,642)`; upstairs return `(462,299)`; basement return `(760,290)`; old stair placement `(424,430)` maps to `(2,12)`. The visible destination and logged room header decide whether each point hit the intended target.
4. Calibrate the Loft-to-ParlorOne/Two/Three entrances and the Porch-to-Garden/Riverside/Loft entrances from the actual package. Record each attempted relative coordinate, the absolute input coordinate, screenshot and visible arrival title.
5. For close-ups, use a right-button drag over the visible scene canvas to orbit. Current code maps delta-x to yaw and delta-y to pitch. Use the middle button to pan and the wheel to zoom. Keep the cursor outside the HUD during those gestures. Record start/end coordinates and the direction of each move.
6. Verify the first view, one right-oblique view and one left-oblique view on the main front opening and a return stair door before expanding the identical gesture pattern to all listed interfaces.

## Full hosted pass

Use the same source CI artifact and fresh isolated save. The full run covers:

- Main hall Aero and warm wood comparison, and one panorama for each of the seven housing/porch scenes.
- All nine scene entries and their eighteen `title`/`aero_title` Chinese labels; Garden and Riverside are exterior destinations, so their labels are checked separately from the seven housing/porch panoramas.
- Main hall back/left/right doorways, front doorway and both exterior stair approaches; the three side rooms and two stair levels are reached using visible mouse clicks.
- Upstairs and basement rear return stairs, plus the three Porch doors to Garden, Riverside and Loft.
- A straight close-up and two oblique views for every required doorway/stair opening. Use real right-drag input, then capture each settled view.
- Old stair footprint `(2,12)`: place a real catalog item with a visible click; save; close/reopen; compare the layout hash and screenshot.

## Visual review

Review the exact uploaded images and route videos for black blocks, overly dark stairs or rails, the door leaf crossing the upper-right frame, trim/baseboard intersections, heavy shadows, disconnected stair landings and room layout/material quality. Check each title and Chinese decoration label at readable scale. Log actual outcomes beside the capture filename; OCR or successful command exit is not visual acceptance.

Keep each run's input log, source pins, archive and binary hashes, route videos, screenshots, contact sheets, before/after save JSON and the GitHub QA run ID. Findings are reported with evidence coordinates and must be rechecked on the repaired fixed CI artifact.
