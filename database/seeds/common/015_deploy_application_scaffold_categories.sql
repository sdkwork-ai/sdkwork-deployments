-- Deploy application-template marketplace: the initial category taxonomy.
--
-- The scaffold taxonomy mirrors the application category taxonomy owned by
-- `sdkwork-appstore` (database/seeds/common/003|004|015|017_*.sql) so the two
-- App Center category pages show the same 20 categories. Keep the keys, names,
-- and sort orders identical; `tests/contract/template-category-seed.contract.test.mjs`
-- fails when this list drifts.
--
-- Categories are tenant-scoped reference data (`deploy_application_scaffold_category`)
-- and the publish API requires one. A freshly provisioned tenant therefore
-- cannot publish a template until the taxonomy exists. This seed is the
-- baseline set shipped with every profile; platform administrators may extend,
-- rename or disable it afterwards.
--
-- Keys are stable per tenant and are the dedupe key for reseeds. Reserved ids
-- (DATABASE_SPEC section 6.4) keep the rows stable across installs:
-- 910001300001..020 and UUIDs 91000130-0000-4000-8000-000000000001..020.
--
-- The conflict target is the live tenant/key unique index, not the reserved id:
-- an administrator-created category with the same key is updated in place
-- instead of aborting the whole seed.
WITH seed
    (id, uuid, category_key, display_name, description, sort_order) AS (
    VALUES
        (910001300001, '91000130-0000-4000-8000-000000000001', 'apps',
         '应用', '通用应用与工具', 10),
        (910001300002, '91000130-0000-4000-8000-000000000002', 'games',
         '游戏', '休闲与竞技游戏', 20),
        (910001300003, '91000130-0000-4000-8000-000000000003', 'tools',
         '工具', '效率与实用工具', 30),
        (910001300004, '91000130-0000-4000-8000-000000000004', 'productivity',
         '效率', '办公与生产力', 40),
        (910001300005, '91000130-0000-4000-8000-000000000005', 'education',
         '教育', '学习与教育类应用', 50),
        (910001300006, '91000130-0000-4000-8000-000000000006', 'entertainment',
         '娱乐', '影音与娱乐内容', 60),
        (910001300007, '91000130-0000-4000-8000-000000000007', 'ai-assistants',
         'AI 助手与对话', 'AI 助手、对话与大模型客户端', 100),
        (910001300008, '91000130-0000-4000-8000-000000000008', 'ai-coding',
         'AI 编程与 Agent', 'AI 编程工具与智能体平台', 110),
        (910001300009, '91000130-0000-4000-8000-000000000009', 'ai-creative',
         'AI 创意与音视频', 'AI 创意设计、图像与音视频生成', 120),
        (910001300010, '91000130-0000-4000-8000-000000000010', 'ai-productivity',
         'AI 生产力与知识库', 'AI 生产力工具与知识库', 130),
        (910001300011, '91000130-0000-4000-8000-000000000011', 'ai-games',
         'AI 智能体游戏', 'AI 驱动的智能体游戏', 140),
        (910001300012, '91000130-0000-4000-8000-000000000012', 'ai-model-eval',
         'AI模型测评', '多规格 AI 模型与 Agent 能力测评，每个规格独立评分与评论', 145),
        (910001300013, '91000130-0000-4000-8000-000000000013', 'edu-experiment',
         '教育实验应用', '覆盖 K12、大学与专业应用的教育实验测评', 146),
        (910001300014, '91000130-0000-4000-8000-000000000014', 'culture-tourism',
         '文旅应用', '覆盖旅游景点智能导览、行程规划与多语言讲解的文旅测评', 147),
        (910001300015, '91000130-0000-4000-8000-000000000015', 'healthcare',
         '医疗卫生应用', '覆盖临床辅助、公共卫生、健康管理、医药器械与医学教育的医疗测评', 148),
        (910001300016, '91000130-0000-4000-8000-000000000016', 'board-games',
         '棋牌游戏', '棋牌与休闲对弈游戏', 150),
        (910001300017, '91000130-0000-4000-8000-000000000017', 'mini-games',
         '微信小游戏', '微信小游戏合集', 160),
        (910001300018, '91000130-0000-4000-8000-000000000018', 'mobile-games',
         '精品手游', '精品移动端游戏', 170),
        (910001300019, '91000130-0000-4000-8000-000000000019', 'office',
         '办公软件', '文档协作、音视频会议、邮箱网盘与效率办公', 175),
        (910001300020, '91000130-0000-4000-8000-000000000020', 'utilities',
         '实用程序与工具', '效率工具与实用程序', 180)
)
INSERT INTO deploy_application_scaffold_category
    (id, uuid, tenant_id, organization_id, parent_id, category_key,
     display_name, description, sort_order, status, created_by, updated_by,
     created_at, updated_at, version, deleted_at)
SELECT
    seed.id, seed.uuid, 100001, 0, NULL, seed.category_key,
    seed.display_name, seed.description, seed.sort_order, 'ACTIVE', NULL, NULL,
    CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 1, NULL
FROM seed
ON CONFLICT (tenant_id, category_key) WHERE deleted_at IS NULL
DO UPDATE SET
    organization_id = EXCLUDED.organization_id,
    parent_id = EXCLUDED.parent_id,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    sort_order = EXCLUDED.sort_order,
    status = 'ACTIVE',
    updated_at = CURRENT_TIMESTAMP,
    deleted_at = NULL;

-- Retire the previous platform-oriented taxonomy. Categories still referenced
-- by a live template are kept so the marketplace does not lose its grouping;
-- unreferenced rows disappear from the browse tree (the app plane excludes
-- soft-deleted rows).
UPDATE deploy_application_scaffold_category AS category
SET status = 'DISABLED',
    deleted_at = CURRENT_TIMESTAMP,
    updated_at = CURRENT_TIMESTAMP,
    version = category.version + 1
WHERE category.tenant_id = 100001
  AND category.deleted_at IS NULL
  AND category.category_key IN (
      'web-h5',
      'pc-desktop',
      'mobile-native',
      'cross-platform',
      'mini-program',
      'api-service',
      'full-stack',
      'ai-agent',
      'developer-tooling',
      'other'
  )
  AND NOT EXISTS (
      SELECT 1
      FROM deploy_application_scaffold AS scaffold
      WHERE scaffold.category_id = category.id
        AND scaffold.deleted_at IS NULL
  );
