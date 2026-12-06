/**
 * File:           recipe.ts
 * Description:    Typing for recipe steps, ingredients, etc
 * Programmer:     Lillian Brooks-Kanost, Claude Sonnet 5.5
 * Created:        11/7/2026
 * Last revised:   12/1/2026
 *
 * Revisions:
 *   11/17/2026 - add typing for recipes saved in localStorage
 *   11/19/2026 - add ingredient type
 *   
 *
 * Preconditions:  n/a
 * Postconditions: returns Recipe or SavedRecipe objects
 * Errors:         n/a
 */

export type RecipeStep = {
  text: string
  timerSeconds?: number   
}

export type Ingredient = {
  quantity: string 
  unit: string     
  name: string     
}

export type Recipe = {
  title: string
  sourceUrl: string
  servings?: number
  totalTimeMinutes?: number
  ingredients: Ingredient[]
  steps: RecipeStep[]
}

export type SavedRecipe = Recipe & { slug: string }

export function formatIngredient({ quantity, unit, name }: Ingredient): string {
  return [quantity, unit, name].filter((part) => part !== '').join(' ')
}

//hardcoded
export const RECIPES: Recipe[] = [
  {
    title: 'Thick-Cut Bacon in the Oven',
    sourceUrl: 'https://www.allrecipes.com/recipe/281936/thick-cut-bacon-in-the-oven/',
    servings: 8,
    totalTimeMinutes: 20,
    ingredients: [{quantity: '16', unit: 'slices', name: "thick-cut bacon"}],
    steps: [
      { text: 'Preheat the oven to 400 degrees F (200 degrees C). ' },
      { text: 'Line a rimmed baking sheet with aluminum foil and place a baking rack on top. Arrange bacon strips on the baking rack. ' },
      { text: 'Bake in the preheated oven until crispy, 15 to 20 minutes.', timerSeconds: 900 },
    ],
  },
  {
    title: 'John Gibbons\'s Boilermaker',
    sourceUrl: 'https://github.com/jwgibbo/recipes/blob/master/boilermaker.txt',
    servings: 1,
    totalTimeMinutes: 5,
    ingredients: [{quantity: '1', unit: '', name: 'beer'}, {quantity: '1', unit: 'shot', name: 'whiskey'}],
    steps: [{text: 'Add all ingredients to stomach'}],
  },
  {
    title: 'Awesome and Easy Creamy Corn Casserole',
    sourceUrl: 'https://www.allrecipes.com/recipe/18906/awesome-and-easy-creamy-corn-casserole/',
    servings: 8,
    totalTimeMinutes: 55,
    ingredients: [{quantity: '1', unit: '15 ounce can', name: 'whole kernel corn, drained'}, {quantity: '1', unit: '14.75 ounce can', name: 'creamed corn'}],
    steps: [
      {text: 'Gather all ingredients. Preheat the oven to 350 degrees F (175 degrees C). Lightly grease a 9x9-inch baking dish. ' },
      {text: 'Stir whole and creamed corn, cornbread mix, sour cream, melted butter, and eggs together in a medium bowl until well combined. ' },
      {text: 'Spoon mixture into the prepared dish. ' },
      {text: 'Bake in the preheated oven until the top is golden brown and the center is just set, about 45 minutes. ', timerSeconds: 2700 },
      {text: 'Serve and enjoy! ' },
    ],
  },
]