/**
 * File:           CookbookPage.tsx
 * Description:    Renders home page
 * Programmer:     Sean Crosby, Lillian Brooks-Kanost, Claude Sonnet 5.5
 * Created:        11/7/2026
 * Last revised:   12/5/2026
 *
 * Revisions:
 *   11/17/2026 - added saved recipes in localStorage
 *   12/5/2026 - made it look nice
 *
 * Preconditions:  n/a
 * Postconditions: renders Cookbook page
 * Errors:         Invalid http link provided to url form - url is rejected
 *                 Webscraper fails to parse http link - error message shown
 */

import { Link, useNavigate } from 'react-router'
import { useRecipes } from '../hooks/useRecipe'
import { useState } from 'react'
import type { SubmitEvent } from 'react'
import { parseHttpUrl, importRecipe } from '../lib/url'
import RecipeForm from './RecipeForm'
import Dropdown from '../components/Dropdown'
import { IoChevronDown } from 'react-icons/io5'
import { TbBowlSpoonFilled } from "react-icons/tb";
import { GitHubCorner } from "../App";
import { IconCarousel } from '../components/IconCarousel'

//Form for inputting recipe urls that need to be parsed
function ImportForm() {
  const [url, setUrl] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const navigate = useNavigate()

  async function handleSubmit(e: SubmitEvent<HTMLFormElement>) {
    e.preventDefault()
    const parsed = parseHttpUrl(url)
    if (parsed === null) {
      setError('Please enter a valid http(s) link.')
      return
    }
    setError(null)
    setLoading(true)
    try {
      const saved = await importRecipe(parsed.href)
      navigate(`/recipe/${saved.slug}`)
    } catch (err) {
      console.error('Recipe import failed:', err)
      setError(err instanceof Error ? err.message : 'Import failed.')
    } finally {
      setLoading(false)
    }
  }

  return (
    <form onSubmit={handleSubmit} className="flex flex-col gap-2">
      <div className="flex gap-2">
        <input
          id="recipe-url"
          type="text"
          value={url}
          onChange={(e) => { setUrl(e.target.value); setError(null) }}
          placeholder='Import a Recipe URL ( https://... )'
          className="flex-1 rounded-lg border border-slate-300 px-3 py-2"
        />
        <button type="submit" 
          disabled={loading}
          className={`rounded-lg px-4 py-2 text-white hover:bg-indigo-700 ${ loading ? ' bg-indigo-200' : ' bg-indigo-600'}`}>
          {loading
            ? <img src="/Tomato.svg" alt="Loading" className="h-[1em] w-[1em] animate-spin" />
            : <TbBowlSpoonFilled />}
        </button>
      </div>
      {error && <p role="alert" className="text-rose-600">{error}</p>}
    </form>
  )
}

export default function CookbookPage() {
  const recipes = useRecipes()
  return (
    <div>
      <GitHubCorner />
      <main className="mx-auto flex max-w-xl flex-col gap-4 px-6 py-16">
        <div className="flex justify-center items-center flex-col">
          <img src="/img/HeyChefLogo.png" className="w-100" alt="HeyChefLogo" />
          <p className="text-3s font-bold">Compatible with:</p>
          <IconCarousel />
        </div>
        <ImportForm />
        <details className="group rounded-lg border border-slate-200">
          <summary className="cursor-pointer px-4 py-3 font-medium flex flex-row">
            <div className="flex grow">
            Create your own recipe 
            </div>
            <div className="flex grow justify-end">
              <IoChevronDown aria-hidden="true" className="transition-transform group-open:rotate-180" />
            </div>
          </summary>
          <div className="border-t border-slate-200 p-4">
            <RecipeForm />
          </div>
        </details>
        <Dropdown label={`Saved recipes (${recipes.length})`}>
          {recipes.length === 0 ? (
            <p className="px-2 py-2 text-slate-500">No saved recipes yet.</p>
          ) : (
            <ul className="flex flex-col">
              {recipes.map((recipe) => (
                <li key={recipe.slug}>
                  <Link to={`/recipe/${recipe.slug}`} className="block rounded-md px-2 py-2 hover:bg-slate-100">
                    {recipe.title}
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </Dropdown>
      </main>
    </div>
    
  )
}