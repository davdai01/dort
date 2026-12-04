# History and recovery commands

[User guide](README.md) · [Command reference](commands.md)

```sh
dort history
dort --json recovery list
```

`history` and `recovery list` inspect all local operation records. They do not change files or replay work.

```sh
dort rollback REPOSITORY_ID OPERATION_ID --dry-run
dort rollback REPOSITORY_ID OPERATION_ID

dort recovery resume REPOSITORY_ID OPERATION_ID --dry-run
dort recovery abandon REPOSITORY_ID OPERATION_ID --dry-run
```

- `rollback`: reverse an unchanged file or declaration operation, or restore an interrupted pin change.
- `resume`: continue an intact repository setup.
- `abandon`: mark an incomplete setup abandoned. It keeps any published repository and registration.

For an interrupted generated update, replacement or recreation, open **Recovery** and choose **Review generated recovery** (`u`), or run:

```sh
dort recovery recover-update --dry-run
dort recovery recover-update
```

The new file may already be at the destination. Recovery checks the destination, private path and deployment record before closing the action. It never publishes a staged file. After a successful recreation the private file is absent. If recovery stops, keep any files and check the reported paths. If the destination folder moved, use the reported private folder device and inode to identify it. Dort blocks other writes across all repositories until recovery finishes.

Recovery checks current files and refuses changed state. It never runs automatically. An unresolved or damaged record can block new writes until you inspect it.
