import { resolveViteEnvironment } from '../../../sdkwork-specs/tools/vite-runtime-profile.mjs';
import { resolveBrowserDistOutDir } from '../../../sdkwork-specs/tools/browser-dist-layout.mjs';
import { createSdkworkCredentialEntryBootstrapVitePlugin } from '../../../sdkwork-iam/apps/sdkwork-iam-common/packages/sdkwork-iam-credential-entry/src/vite.ts';
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const PROFILE_MODE_PATTERN = /^(standalone|cloud)\.(development|test|staging|demo|production)$/u;



function resolveViteDeploymentProfile(mode: string | undefined, processEnv = process.env) {
  const profileMatch = /^(standalone|cloud)\./u.exec(mode ?? '');
  return profileMatch?.[1]
    ?? processEnv.SDKWORK_DEPLOYMENT_PROFILE
    ?? 'standalone';
}

export default defineConfig(({ mode }) => {
  const environment = resolveViteEnvironment(mode, process.env);
  const bootstrapPlugin = createSdkworkCredentialEntryBootstrapVitePlugin({
    environment,
  });
  return {
    plugins: [
      react(),
      ...(bootstrapPlugin ? [bootstrapPlugin] : []),
      {
        // Dev shadow (BROWSER_RUNTIME_ENV_SPEC section 2-3): serve the
        // per-profile etc/browser source for public/runtime-env.json so a
        // deploy-time document cannot poison the dev server.
        name: 'sdkwork-deployments-pc-runtime-env-dev-shadow',
        configureServer(server) {
          server.middlewares.use('/runtime-env.json', (req, res, next) => {
            if (req.method !== 'GET' && req.method !== 'HEAD') {
              next();
              return;
            }
            const profileId = PROFILE_MODE_PATTERN.test(mode) ? mode : 'standalone.development';
            const source = resolve(import.meta.dirname, 'etc', 'browser', `runtime-env.${profileId}.json`);
            res.setHeader('Content-Type', 'application/json');
            res.end(readFileSync(source, 'utf8'));
          });
        },
      },
    ],
    // One React instance, whichever repo a module is authored in.
    //
    // This app composes `@sdkwork/ui-pc-react` (DataTable et al.) straight from
    // the `sdkwork-ui` repo through a workspace link, and every capability package
    // under `packages/` imports `react` itself. Without a dedupe list each importer
    // resolves `react` from *its own* repo's store, so the framework component and
    // the component that renders it end up on two different React copies and the
    // shared internals come back null — reported as "Invalid hook call" from
    // whichever hook runs first (`cross-repo-duplicate-react-vitest`).
    //
    // The list is the same one `apps/sdkwork-webserver-pc/vite.config.ts` carries,
    // which is the closest sibling: same workspace-link shape, same framework.
    resolve: {
      // Workspace SDKs are consumed as TypeScript sources through
      // `package.json#exports`. Vite's default order tries `.js` before `.ts`,
      // so a gitignored `tsc` artifact left inside `generated/server-openapi/src`
      // would shadow the regenerated source. TypeScript is the authority.
      extensions: [".mts", ".ts", ".tsx", ".mjs", ".js", ".jsx", ".json"],
      dedupe: ["react", "react-dom", "react-router", "react-router-dom"],
    },
    server: { port: 5181, strictPort: false },
    preview: { port: 4181 },
    build: {
      outDir: resolveBrowserDistOutDir(
        environment,
        resolveViteDeploymentProfile(mode, process.env),
      ),
      target: "es2022",
      sourcemap: true,
    },
  };
});
