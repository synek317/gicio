/** How a GitHub pull request or GitLab merge request URL reads (`PR #12`, `MR !12`), or `null` for
 *  anything else. The backend parses it for real; this only tells the start screen what it got. */
export function pullRequestLabel(raw: string): string | null {
  const url = raw.trim().replace(/^https?:\/\//, '');
  if (/^[\w.-]+(:\d+)?\/[\w.-]+\/[\w.-]+\/pull\/\d+(?:[/?#].*)?$/.test(url)) return `PR #${url.match(/\/pull\/(\d+)/)![1]}`;
  if (/^[\w.-]+(:\d+)?(\/[\w.-]+){2,}\/-\/merge_requests\/\d+(?:[/?#].*)?$/.test(url)) return `MR !${url.match(/\/merge_requests\/(\d+)/)![1]}`;
  return null;
}
