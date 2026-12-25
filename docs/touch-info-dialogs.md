# Touch information dialogs (isolated follow-up, for visual review)
 
The hover audit found two interactive information surfaces that were not
reliably available to touch: the race-route preview (node reward, risk,
difficulty and rank filtering) and the dyno measurement chart. The route
previously committed the node on first tap, leaving no safe way to inspect it.
 
* On touch, every non-start route node, including unavailable/completed nodes,
  opens persistent details. Closed/locked entries only offer Fermer. Available
  nodes offer Annuler and a separate Lancer la course / Révéler action. The
  same existing engine action and route animation run once, only after confirm.
* Rank controls on touch are larger and show an explicit preview of the next
  tree ceiling and availability. Cancel is read-only. Confirm uses existing
  op33 and can't select a locked rank. Desktop immediate click/hover remains.
* After a dyno pull has measurement samples, tap the graph to interpolate a
  sample at the selected RPM, respecting the recorded range. A persistent
  dialog displays RPM, power, torque and Close. Desktop hover remains and
  the bench never modifies the campaign save.
* Modal navigation is isolated; Escape/Back cancels the dialog. The large
  footer uses a 44-point touch-height target on the tested landscape sizes.
  The active race pedal/gear gestures were not altered or covered by popups.
  The map preview occurs before starting a race. The reward draft is handled
  in an independent fix. Cosmetic paint panel highlighting is not information
  and is left unchanged.
 
No general UI redesign, new screens or graphical assets were added. This is a
small isolated candidate for review alongside the responsive foundation; do
not treat full adaptive content reflow or physical Android installation as
verified solely from these tests.
