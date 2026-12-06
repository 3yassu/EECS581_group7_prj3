/**
 * File:           useRecipe.ts
 * Description:    Components call this to read recipes saved in localstorage
 * Programmer:     Lillian Brooks-Kanost, Claude Sonnet 5.5
 * Created:        11/17/2026
 * Last revised:   11/17/2026
 * 
 * Revisions: n/a
 *
 * Preconditions:  n/a
 * Postconditions: Callers are able to access recipes saved in localstorage
 * Errors:         n/a
 */

import { useSyncExternalStore } from 'react'
import { getRecipes, subscribe } from '../lib/recipeStore'
 
// Components call this to read the saved recipes
export function useRecipes() {
  return useSyncExternalStore(subscribe, getRecipes)
}
