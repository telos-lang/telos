import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, ".", "");
  const systemHostTarget = env.TELOS_SYSTEM_HOST_URL || "http://127.0.0.1:43120";

  return {
    plugins: [react()],
    server: {
      host: "127.0.0.1",
      port: 3001,
      proxy: {
        "/_telos/system/v1": {
          target: systemHostTarget,
          changeOrigin: false,
        },
      },
    },
  };
});
