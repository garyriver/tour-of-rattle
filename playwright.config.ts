import { defineConfig, devices } from '@playwright/test';

const url = 'http://127.0.0.1:4173/tour-of-rattle/';

export default defineConfig({
  testDir: 'e2e',
  // Each page holds the compiler in about 1 GB of memory.
  workers: 1,
  timeout: 90_000,
  forbidOnly: Boolean(process.env.CI),
  use: { baseURL: url, trace: 'retain-on-failure' },
  webServer: {
    command: 'pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort',
    url,
    reuseExistingServer: !process.env.CI,
  },
  projects: [
    { name: 'chromium', use: devices['Desktop Chrome'] },
    { name: 'firefox', use: devices['Desktop Firefox'] },
    { name: 'webkit', use: devices['Desktop Safari'] },
  ],
});
