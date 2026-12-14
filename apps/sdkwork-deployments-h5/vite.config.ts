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
        name: 'sdkwork-deployments-h5-runtime-env-dev-shadow',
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
    // One React instance, whichever repo a module is authored in — same dedupe
    // list `apps/sdkwork-deployments-pc/vite.config.ts` carries.
    resolve: {
      // Workspace SDKs are consumed as TypeScript sources; a stale gitignored
      // `tsc` artifact under `generated/server-openapi/src` must not shadow the
      // regenerated source.
      extensions: [".mts", ".ts", ".tsx", ".mjs", ".js", ".jsx", ".json"],
      dedupe: ["react", "react-dom", "react-router", "react-router-dom"],
    },
    server: { port: 5182, strictPort: false },
    preview: { port: 4182 },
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
