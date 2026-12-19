import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  // Göreli yollar: site hem suleyman-kara.github.io/shock-convert/ altında hem de
  // kendi alan adının kökünde aynı derlemeyle çalışır.
  base: "./",
});
