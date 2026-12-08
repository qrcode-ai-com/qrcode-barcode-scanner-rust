// The module homepage is its GitHub documentation. The page judge needs the
// Joomla key to enforce the single optional credit independently of that URL.
export function pageCheckArgs(page, directory) {
  return ['check-demo-page.py', page, '--example', directory, '--page-key', 'integrations/joomla'];
}
