import { Link, useNavigate } from 'react-router'
import { useRecipes } from '../hooks/useRecipe'
import { useState } from 'react'
import type { SubmitEvent } from 'react'
import { parseHttpUrl, importRecipe } from '../lib/url'
import RecipeForm from './RecipeForm'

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
      <label htmlFor="recipe-url" className="font-medium">Import a recipe</label>
      <div className="flex gap-2">
        <input
          id="recipe-url"
          type="text"
          value={url}
          onChange={(e) => { setUrl(e.target.value); setError(null) }}
          placeholder="https://..."
          className="flex-1 rounded-lg border border-slate-300 px-3 py-2"
        />
        <button
          type="submit"
          disabled={loading}
          className="rounded-lg bg-indigo-600 px-4 py-2 text-white hover:bg-indigo-700 disabled:opacity-50"
        >
          {loading ? 'Importing...' : 'Import'}
        </button>
      </div>
      {error && <p role="alert" className="text-rose-600">{error}</p>}
    </form>
  )
}

export default function CookbookPage() {
  const recipes = useRecipes()
  return (
    <main className="mx-auto flex max-w-xl flex-col gap-8 px-6 py-16">
      <h1 className="text-3xl font-bold">My Cookbook</h1>
      <ImportForm />
      <details className="rounded-lg border border-slate-200">
        <summary className="cursor-pointer px-4 py-3 font-medium">Create your own recipe</summary>
        <div className="border-t border-slate-200 p-4">
          <RecipeForm />
        </div>
      </details>
      <h2 className="text-xl font-semibold">Load recipe</h2>
      <ul className="flex flex-col gap-2">
        {recipes.map((recipe) => (
            <li key={recipe.slug}>
                <Link to={`/recipe/${recipe.slug}`} className="block rounded-lg border border-slate-200 px-4 py-3 hover:bg-slate-50">
              {recipe.title}
            </Link>
          </li>
        ))}
      </ul>
    </main>
  )
}