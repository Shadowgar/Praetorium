CREATE TABLE memory_scope (
    scope_id INTEGER PRIMARY KEY,
    fid TEXT NOT NULL,
    source TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK(revision > 0),
    last_id BLOB NOT NULL CHECK(length(last_id) = 8),
    active_id BLOB CHECK(length(active_id) = 8),
    UNIQUE(fid, source),
    FOREIGN KEY (scope_id, active_id) REFERENCES memory_record(scope_id, id)
        DEFERRABLE INITIALLY DEFERRED
) STRICT;

CREATE TABLE memory_record (
    scope_id INTEGER NOT NULL REFERENCES memory_scope(scope_id) ON DELETE CASCADE,
    id BLOB NOT NULL CHECK(length(id) = 8 AND id <> X'0000000000000000'),
    kind TEXT NOT NULL CHECK(kind IN ('objective', 'note', 'proposal')),
    position INTEGER NOT NULL CHECK(position >= 0),
    title TEXT,
    description TEXT,
    constraints TEXT,
    criterion TEXT CHECK(criterion IN (
        'credit_balance', 'scanned_systems', 'exobiology_earnings', 'destination', 'manual'
    )),
    target_number BLOB CHECK(length(target_number) = 8),
    target_system TEXT,
    author TEXT CHECK(author IN ('commander', 'model')),
    status TEXT CHECK(status IN ('running', 'paused', 'completed')),
    confirmed BLOB CHECK(length(confirmed) = 8),
    estimate BLOB CHECK(length(estimate) = 8),
    progress_source TEXT CHECK(progress_source IN (
        'commander_report', 'balance_snapshot', 'full_system_scan', 'vista_genomics_sale', 'journal_arrival'
    )),
    observed_at INTEGER,
    note_kind TEXT CHECK(note_kind IN ('preference', 'decision')),
    note_text TEXT,
    share_with_ask INTEGER CHECK(share_with_ask IN (0, 1)),
    at INTEGER,
    accepted_objective_id BLOB CHECK(length(accepted_objective_id) = 8),

    PRIMARY KEY(scope_id, id),
    UNIQUE(scope_id, kind, position),
    FOREIGN KEY (scope_id, accepted_objective_id) REFERENCES memory_record(scope_id, id)
        DEFERRABLE INITIALLY DEFERRED,

    CHECK(CASE WHEN kind = 'note' THEN
        title IS NULL AND description IS NULL AND constraints IS NULL
        AND criterion IS NULL AND target_number IS NULL AND target_system IS NULL
        ELSE title IS NOT NULL AND description IS NOT NULL AND constraints IS NOT NULL
        AND criterion IS NOT NULL
        AND CASE WHEN criterion = 'destination' THEN target_system IS NOT NULL AND target_number IS NULL
            ELSE target_number IS NOT NULL AND target_system IS NULL END
    END),
    CHECK(CASE WHEN kind = 'objective' THEN
        author IS NOT NULL AND status IS NOT NULL
        ELSE author IS NULL AND status IS NULL AND confirmed IS NULL
    END),
    CHECK(CASE WHEN confirmed IS NULL THEN
        estimate IS NULL AND progress_source IS NULL AND observed_at IS NULL
        ELSE progress_source IS NOT NULL
    END),
    CHECK(CASE WHEN kind = 'note' THEN
        note_kind IS NOT NULL AND note_text IS NOT NULL AND share_with_ask IS NOT NULL
        ELSE note_kind IS NULL AND note_text IS NULL AND share_with_ask IS NULL
    END),
    CHECK(CASE WHEN kind = 'proposal' THEN at IS NOT NULL
        ELSE at IS NULL AND accepted_objective_id IS NULL END)
) STRICT, WITHOUT ROWID;

CREATE TABLE draft_step (
    scope_id INTEGER NOT NULL,
    record_id BLOB NOT NULL CHECK(length(record_id) = 8),
    position INTEGER NOT NULL CHECK(position >= 0),
    text TEXT NOT NULL,
    milestone INTEGER NOT NULL CHECK(milestone IN (0, 1)),
    done INTEGER NOT NULL CHECK(done IN (0, 1)),
    PRIMARY KEY(scope_id, record_id, position),
    FOREIGN KEY (scope_id, record_id) REFERENCES memory_record(scope_id, id) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;

CREATE TABLE objective_history (
    scope_id INTEGER NOT NULL,
    objective_id BLOB NOT NULL CHECK(length(objective_id) = 8),
    position INTEGER NOT NULL CHECK(position >= 0),
    at INTEGER NOT NULL,
    change_kind TEXT NOT NULL CHECK(change_kind IN ('created', 'edited', 'selected', 'status', 'progress')),
    status TEXT CHECK(status IN ('running', 'paused', 'completed')),
    confirmed BLOB CHECK(length(confirmed) = 8),
    estimate BLOB CHECK(length(estimate) = 8),
    progress_source TEXT CHECK(progress_source IN (
        'commander_report', 'balance_snapshot', 'full_system_scan', 'vista_genomics_sale', 'journal_arrival'
    )),
    observed_at INTEGER,
    PRIMARY KEY(scope_id, objective_id, position),
    FOREIGN KEY (scope_id, objective_id) REFERENCES memory_record(scope_id, id) ON DELETE CASCADE,
    CHECK((change_kind = 'status') = (status IS NOT NULL)),
    CHECK(CASE WHEN change_kind = 'progress' THEN
        confirmed IS NOT NULL AND progress_source IS NOT NULL
        ELSE confirmed IS NULL AND estimate IS NULL AND progress_source IS NULL AND observed_at IS NULL
    END)
) STRICT, WITHOUT ROWID;
