import { Link } from 'react-router'
import { useRecipes } from '../hooks/useRecipe'
import { useState } from 'react'
import type { SubmitEvent } from 'react'
import { parseHttpUrl, importRecipe } from '../lib/url'
import RecipeForm from './RecipeForm'

function ImportForm() {
  const [url, setUrl] = useState('')
  const [error, setError] = useState<string | null>(null)

  function handleSubmit(e: SubmitEvent<HTMLFormElement>) {
    e.preventDefault()
    const parsed = parseHttpUrl(url)
    if (parsed === null) {
      setError('Please enter a valid http(s) link.')
      return
    }
    setError(null)
    importRecipe(parsed.href)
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
        <button type="submit" className="rounded-lg bg-indigo-600 px-4 py-2 text-white hover:bg-indigo-700">
          Import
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
      <div className="flex justify-center items-center flex-col">
        <h1 className="text-7xl font-bold p-10">Hey Chef!</h1>
        <p className="text-3s font-bold">Compatible with:</p>
        <div className="flex flex-row">
          <img src="/img/allrecipes.png" className="w-50" alt="Allrecipes" />
        </div>
      </div>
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