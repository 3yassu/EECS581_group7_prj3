/**
 * File:           App.tsx
 * Description:    renders website
 * Programmer:     Lillian Brooks-Kanost, Thad Flournoy, Claude Sonnet 5.5
 * Created:        10/27/2026
 * Last revised:   12/6/2026
 *
 * Revisions:
 *   12/6/2026 - added github link
 *
 * Preconditions:  n/a
 * Postconditions: renders website
 * Errors:         n/a
 */

import { Routes, Route } from 'react-router'
import CookbookPage from './pages/CookbookPage'
import RecipePage from './pages/RecipePage'

const GITHUB_URL = 'https://github.com/3yassu/EECS581_group7_prj3'

// "GitHub corner" ribbon, from https://github.com/tholman/github-corners
// (MIT License, Copyright (c) Tim Holman).
function GitHubCorner() {
  return (
    <a
      href={GITHUB_URL}
      target="_blank" // new tab, so clicking it mid-recipe doesn't end the cooking session
      rel="noopener noreferrer"
      aria-label="View the source on GitHub"
      className="github-corner absolute top-0 right-0 z-40 block h-20 w-20 [clip-path:polygon(0_0,100%_0,100%_100%)]"
    >
      <svg width="80" height="80" viewBox="0 0 250 250" aria-hidden="true" className="fill-white">
        <path d="M0 0l115 115h15l12 27 108 108V0z" className="fill-slate-900" />
        <path
          className="octo-arm"
          style={{ transformOrigin: '130px 106px' }}
          d="M128 109c-15-9-9-19-9-19 3-7 2-11 2-11-1-7 3-2 3-2 4 5 2 11 2 11-3 10 5 15 9 16"
        />
        <path
          className="octo-body"
          d="M115 115s4 2 5 0l14-14c3-2 6-3 8-3-8-11-15-24 2-41 5-5 10-7 16-7 1-2 3-7 12-11 0 0 5 3 7 16 4 2 8 5 12 9s7 8 9 12c14 3 17 7 17 7-4 8-9 11-11 11 0 6-2 11-7 16-16 16-30 10-41 2 0 3-1 7-5 11l-12 11c-1 1 1 5 1 5z"
        />
      </svg>
    </a>
  )
}


function App() {
  return (
    <>
      <GitHubCorner />
      <Routes>
        <Route path="/" element={<CookbookPage />} />
        <Route path="/recipe/:slug" element={<RecipePage />} />
      </Routes>
    </>
  )
}

export default App