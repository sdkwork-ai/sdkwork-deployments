-- sdkwork:migration
-- id: 0027_deploy_vm_dispatch
-- engine: postgres
-- module: deploy
-- purpose: Bind Deployments-owned application deployments to authorized VM
--   Compute operations and retain fenced execution observations.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

ALTER TABLE deploy_deployment
    ADD COLUMN IF NOT EXISTS vm_subject_id VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_project_id VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_task_id VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_compute_operation_id VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_compute_idempotency_key VARCHAR(128),
    ADD COLUMN IF NOT EXISTS vm_workload_operation_id VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_workload_idempotency_key VARCHAR(128),
    ADD COLUMN IF NOT EXISTS vm_runtime_profile VARCHAR(64),
    ADD COLUMN IF NOT EXISTS vm_fencing_generation BIGINT,
    ADD COLUMN IF NOT EXISTS vm_deadline_unix_ms BIGINT,
    ADD COLUMN IF NOT EXISTS vm_dispatch_bound_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS vm_observation_sequence BIGINT,
    ADD COLUMN IF NOT EXISTS vm_observation_idempotency_key VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_observation_status VARCHAR(32),
    ADD COLUMN IF NOT EXISTS vm_execution_ref VARCHAR(256),
    ADD COLUMN IF NOT EXISTS vm_result_digest_sha256 VARCHAR(64),
    ADD COLUMN IF NOT EXISTS vm_observed_at TIMESTAMPTZ;

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_deployment_vm_operation
    ON deploy_deployment (tenant_id, vm_task_id, vm_compute_operation_id, vm_workload_operation_id)
    WHERE vm_compute_operation_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_deployment_vm_observation_key
    ON deploy_deployment (tenant_id, vm_observation_idempotency_key)
    WHERE vm_observation_idempotency_key IS NOT NULL;
