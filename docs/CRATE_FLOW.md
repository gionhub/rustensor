# Crate Flow - rustensor

## Phase 00 flow

    Create crate
      -> configure Cargo metadata
      -> add base documentation
      -> add minimal public API
      -> add smoke tests
      -> run local QA
      -> create phase commit

## Future target flow

    Create checkpoint metadata
      -> add tensor weights
      -> validate checkpoint
      -> serialize payload
      -> write RTEN file
      -> read RTEN file
      -> verify integrity
      -> return checkpoint
