import { expect, test, type Page } from '@playwright/test';

/** Replaces the text of the open file. */
async function write(page: Page, source: string) {
  const editor = page.locator('.cm-content');
  await editor.click();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.press('Delete');
  await editor.fill(source);
}

const program = (body: string) => `#![dialect(Rust)]\n\nfn main() {\n${body}\n}\n`;
const banner = (page: Page) => page.locator('.deck-banner');

test.beforeEach(async ({ page }) => {
  await page.goto('#/lesson/01-hello-dialect');
  await expect(banner(page)).toContainText('VERDICT: PROVED');
});

test('compiles and runs an edit, and says that it is not proved', async ({ page }) => {
  await write(page, program('    println!("edited in the browser: {}", 6 * 7);'));
  await page.getByRole('button', { name: 'Compile & Run' }).click();

  await expect(banner(page)).toContainText('COMPILED AND RAN — NOT PROVED', { timeout: 60_000 });
  await expect(banner(page)).toContainText('exit status: 0');
  await expect(page.locator('.output-deck')).toContainText('edited in the browser: 42');
  await expect(page.locator('.output-deck')).not.toContainText(/VERDICT: PROVED|CI Verified/);

  // The second run uses the loaded toolchain.
  await write(page, program('    let count: u32 = "text";'));
  await page.getByRole('button', { name: 'Compile & Run' }).click();
  await expect(banner(page)).toContainText('COMPILE ERROR', { timeout: 30_000 });
  await page.getByRole('tab', { name: /Diagnostics/ }).click();
  await expect(page.locator('.diag-item')).toContainText('src/main.rt:4');
  await expect(page.locator('.diag-item')).toContainText('expected `u32`');
});

test('stops an endless loop', async ({ page }) => {
  await write(page, program('    loop {}'));
  await page.getByRole('button', { name: 'Compile & Run' }).click();
  await expect(banner(page)).toContainText('Running your program', { timeout: 60_000 });
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(banner(page)).toContainText('STOPPED');
  await expect(page.getByRole('button', { name: 'Compile & Run' })).toBeEnabled();
});

test('presets keep their CI verdicts', async ({ page }) => {
  await write(page, program('    println!("edit");'));
  await page.getByRole('button', { name: 'Reset' }).click();
  await expect(page.getByRole('button', { name: 'Prove & Run' })).toBeVisible();
  await page.getByRole('button', { name: 'Prove & Run' }).click();
  await expect(banner(page)).toContainText('VERDICT: PROVED');
  await expect(banner(page)).toContainText('CI Verified');
});
