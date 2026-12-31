#import "@local/mindtape:0.2.0": *

#show: task.with(
  title: "Show how to gate a push without rerunning checks",
  status: done(2026, 12, 31),
  tags: ("tweak",),
  estimate: (src-files: 1),
)

The README stops at skipping commands, and the gating guide suggests a bare rerun that cannot refresh the record.
