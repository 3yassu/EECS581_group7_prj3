/**
 * File:           useRecipeSteps.ts
 * Description:    Configures recipe steps for the UI
 * Programmer:     Lillian Brooks-Kanost, Sean Crosby, Claude Sonnet 5.5
 * Created:        11/7/2026
 * Last revised:   12/5/2026
 *
 * Revisions:
 *   12/5/2026 - ability to go to a certain step added
 *
 * Preconditions:  Caller provides a recipe that needs to be rendered
 * Postconditions: Information about which step you're on and functions for traversing the steps 
 * Errors:         n/a
 */

import { useState } from 'react'
import type { Recipe } from '../types/recipe'

export function useRecipeSteps(recipe: Recipe) {
  const [stepIndex, setStepIndex] = useState(0)

  const total = recipe.steps.length
  const lastIndex = Math.max(total - 1, 0) // 0 if a recipe has no steps

  const nextStep = () => setStepIndex((i) => Math.min(i + 1, lastIndex))
  const previousStep = () => setStepIndex((i) => Math.max(i - 1, 0))
  const goToStep = (index: number) => setStepIndex(Math.min(Math.max(index, 0), lastIndex))

  return {
    stepIndex,                         
    step: recipe.steps.at(stepIndex), 
    total,
    isFirst: stepIndex === 0,
    isLast: stepIndex >= lastIndex,
    nextStep,
    previousStep,
    goToStep,
  }
}