// Off-camera preparation shared by the clips: the states a clip starts from, reached through the UI
// itself, as fast as gicio allows.
import { ui } from './ui.mjs';

/** The start screen filled in: Claude Code with opus, balanced steps, the task as the description. */
export async function fillStart(d) {
  const { aiField, option, stepsField } = ui(d.page);
  await d.click(aiField());
  await d.click(option('opus'));
  await d.key('Escape');
  await d.click(stepsField());
  await d.click(option('Balanced'));
  await d.key('Escape');
  await d.page.locator('#start-intent').fill(d.project.task);
}

/** The start screen with only the description filled in; the AI and the steps are left as they come. */
export async function fillDescription(d) {
  await d.page.locator('#start-intent').fill(d.project.task);
}

/** A review opened and planned by the AI, on its first step. */
export async function openReview(d) {
  const { button } = ui(d.page);
  await fillStart(d);
  await d.click(button('Start review'));
  await d.page.waitForFunction(() => !document.querySelector('.planning'), null, { timeout: 60000 });
  await d.click(d.page.locator('.qitem').first());
  // cargo clippy or dotnet build runs by itself when a review opens; its findings are in before the clip starts.
  await d.page.waitForFunction(() => /findings/.test(document.querySelector('.later-step .qmeta')?.textContent ?? ''), null, { timeout: 30000 });
  await d.wait(300);
}


/** The description check, done. */
export async function checkDescription(d) {
  const { rightTab, button } = ui(d.page);
  await d.click(rightTab('Description'));
  await d.click(button('Check the change against the description'));
  await d.page.locator('.threads .task-counts').waitFor({ timeout: 30000 });
  await d.click(rightTab('Conversations'));
}

