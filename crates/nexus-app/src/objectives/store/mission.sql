CREATE TABLE mission_plan (
    scope_id INTEGER NOT NULL,
    objective_id BLOB NOT NULL CHECK(length(objective_id) = 8),
    plan_id INTEGER NOT NULL CHECK(plan_id BETWEEN 1 AND 8),
    accepted_revision INTEGER NOT NULL CHECK(accepted_revision > 0),
    revision INTEGER NOT NULL CHECK(revision > 0),
    definition BLOB NOT NULL CHECK(length(definition) BETWEEN 1 AND 8192),
    destination BLOB NOT NULL CHECK(length(destination) BETWEEN 1 AND 4096),
    provenance BLOB NOT NULL CHECK(length(provenance) BETWEEN 1 AND 8192),
    activation BLOB NOT NULL CHECK(length(activation) BETWEEN 1 AND 4096),
    cursor BLOB NOT NULL CHECK(length(cursor) BETWEEN 1 AND 4096),
    status TEXT NOT NULL CHECK(status IN ('running', 'suspended', 'blocked', 'completed', 'abandoned', 'retired')),
    PRIMARY KEY(scope_id, objective_id, plan_id),
    FOREIGN KEY(scope_id, objective_id) REFERENCES memory_record(scope_id, id)
        ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
) STRICT, WITHOUT ROWID;

CREATE TABLE mission_step (
    scope_id INTEGER NOT NULL,
    objective_id BLOB NOT NULL,
    plan_id INTEGER NOT NULL,
    step_id INTEGER NOT NULL CHECK(step_id BETWEEN 1 AND 5),
    position INTEGER NOT NULL CHECK(position BETWEEN 0 AND 4),
    action TEXT NOT NULL CHECK(action IN ('arrive', 'survey', 'map', 'sample', 'sell')),
    predicate BLOB NOT NULL CHECK(length(predicate) BETWEEN 1 AND 4096),
    dependencies BLOB NOT NULL CHECK(length(dependencies) BETWEEN 1 AND 64),
    prerequisites BLOB NOT NULL CHECK(length(prerequisites) BETWEEN 1 AND 1024),
    status TEXT NOT NULL CHECK(status IN ('pending', 'partial', 'complete')),
    completed_at INTEGER,
    CHECK((status = 'complete') = (completed_at IS NOT NULL)),
    PRIMARY KEY(scope_id, objective_id, plan_id, step_id),
    UNIQUE(scope_id, objective_id, plan_id, position),
    FOREIGN KEY(scope_id, objective_id, plan_id) REFERENCES mission_plan(scope_id, objective_id, plan_id)
        ON DELETE CASCADE
) STRICT, WITHOUT ROWID;

CREATE TABLE mission_evidence (
    scope_id INTEGER NOT NULL,
    objective_id BLOB NOT NULL,
    plan_id INTEGER NOT NULL,
    step_id INTEGER NOT NULL,
    segment TEXT NOT NULL CHECK(length(segment) BETWEEN 1 AND 255),
    file_identity BLOB NOT NULL CHECK(length(file_identity) = 16),
    prefix_digest BLOB NOT NULL CHECK(length(prefix_digest) = 32),
    byte_offset BLOB NOT NULL CHECK(length(byte_offset) = 8),
    byte_length INTEGER NOT NULL CHECK(byte_length BETWEEN 1 AND 1048576),
    line_digest BLOB NOT NULL CHECK(length(line_digest) = 32),
    kind TEXT NOT NULL CHECK(kind IN ('arrival', 'scan', 'mapping', 'log', 'sample', 'analyse', 'sale')),
    observed_at INTEGER NOT NULL,
    observation BLOB NOT NULL CHECK(length(observation) BETWEEN 1 AND 4096),
    PRIMARY KEY(scope_id, objective_id, plan_id, step_id, segment, file_identity, byte_offset),
    FOREIGN KEY(scope_id, objective_id, plan_id, step_id) REFERENCES mission_step(scope_id, objective_id, plan_id, step_id)
        ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
