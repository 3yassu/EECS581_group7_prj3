/**
 * File:           RecipePage.tsx
 * Description:    <one or two sentences: what this file is for>
 * Programmer:     Thad Flournoy, Sean Crosby, Lillian Brooks-Kanost, Claude Sonnet 5.5
 * Created:        11/7/2026
 * Last revised:   12/6/2026
 *
 * Revisions:
 *   11/20/2026 - add per-step timers and voice control
 *   12/5/2026 - add info popup and icons
 *   12/6/2026 - tie info popup to sessionstorage
 *
 * Preconditions:  n/a
 * Postconditions: renders recipepage for selected recipe
 * Errors:         n/a
 */

import { useEffect, useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { useRecipeVoice, type RecipeVoiceCommand } from '../hooks/useRecipeVoice'
import { useRecipes } from '../hooks/useRecipe'
import { useRecipeSteps } from '../hooks/useRecipeSteps'
import { formatIngredient, type Ingredient, type Recipe } from '../types/recipe'
import { FaX } from "react-icons/fa6";
import { HiStar } from "react-icons/hi2";
import { CgInfo } from "react-icons/cg";
import { IoChevronBack } from "react-icons/io5";
import { FaAngleLeft, FaAngleRight } from "react-icons/fa6";

// Remembers that the welcome popup was already shown, so it doesn't pop up on every recipe page
const INFO_SEEN_KEY = 'cookbook:infoSeen:v1'
const infoSeenStorage = () => window.sessionStorage

function hasSeenInfo(): boolean {
  try {
    return infoSeenStorage().getItem(INFO_SEEN_KEY) !== null
  } catch {
    return false // storage blocked: behave like a first visit
  }
}

function markInfoSeen() {
  try {
    infoSeenStorage().setItem(INFO_SEEN_KEY, '1')
  } catch {
    // storage blocked: the popup will just show again next time
  }
}

// Words in ingredient names too generic to count as a match on their own
const INGREDIENT_STOPWORDS = new Set([
  'and', 'or', 'of', 'the', 'for', 'with', 'into', 'large', 'small', 'medium',
  'fresh', 'whole', 'chopped', 'diced', 'minced', 'sliced', 'drained', 'divided',
  'melted', 'softened', 'cut', 'thick', 'thin', 'to', 'taste', 'optional',
])

// Returns indices of ingredients with any significant name word (case-insensitive, plural-tolerant) in the step text
function findIngredientsInStep(ingredients: Ingredient[], stepText: string): Set<number> {
  const text = stepText.toLowerCase()
  const matches = new Set<number>()
  ingredients.forEach((ingredient, index) => {
    const words = ingredient.name
      .toLowerCase()
      .split(/[^a-z]+/)
      .filter((word) => word.length > 2 && !INGREDIENT_STOPWORDS.has(word))
    if (words.some((word) => new RegExp(`\\b${word}(?:e?s)?\\b`).test(text))) {
      matches.add(index)
    }
  })
  return matches
}

type StepTimerState = {
  duration: number
  remaining: number
  running: boolean
  deadline: number | null
  visible: boolean
}

// Store an absolute end time so timers keep accurate time between UI updates.
function deadlineAfter(seconds: number) {
  return Date.now() + seconds * 1000
}

function secondsUntil(deadline: number) {
  return Math.max(0, Math.ceil((deadline - Date.now()) / 1000))
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

// Validate persisted values before using them as timer state.
function isStepTimerState(value: unknown): value is StepTimerState {
  return (
    isRecord(value) &&
    typeof value.duration === 'number' &&
    Number.isFinite(value.duration) &&
    value.duration >= 0 &&
    typeof value.remaining === 'number' &&
    Number.isFinite(value.remaining) &&
    value.remaining >= 0 &&
    typeof value.running === 'boolean' &&
    (value.deadline === null ||
      (typeof value.deadline === 'number' && Number.isFinite(value.deadline))) &&
    typeof value.visible === 'boolean' &&
    (!value.running || typeof value.deadline === 'number')
  )
}

function loadStepTimers(storageKey: string, recipe: Recipe): Record<number, StepTimerState> {
  // Start with each step's recipe-provided duration, then overlay saved progress if available.
  const timers = recipe.steps.reduce<Record<number, StepTimerState>>((result, step, index) => {
    const duration = step.timerSeconds ?? 0
    result[index] = {
      duration,
      remaining: duration,
      running: false,
      deadline: null,
      visible: false,
    }
    return result
  }, {})

  try {
    const raw = localStorage.getItem(storageKey)
    if (raw === null) return timers

    const parsed: unknown = JSON.parse(raw)
    if (!isRecord(parsed)) throw new Error('Stored timer state is not an object.')

    for (const [indexText, value] of Object.entries(parsed)) {
      const index = Number(indexText)
      if (!Number.isInteger(index) || index < 0 || index >= recipe.steps.length) continue
      if (!isStepTimerState(value)) {
        console.warn(`Ignoring invalid timer state for recipe step ${index + 1}.`)
        continue
      }

      const remaining = value.running && value.deadline !== null
        ? Math.max(0, Math.ceil((value.deadline - Date.now()) / 1000))
        : value.remaining
      // Recalculate running timers against their deadline so time in a closed tab counts.
      timers[index] = {
        ...value,
        remaining,
        running: value.running && remaining > 0,
        deadline: value.running && remaining > 0 ? value.deadline : null,
      }
    }
  } catch (error) {
    console.warn('Could not read saved timer state:', error)
  }

  return timers
}

function RecipeView({ recipe, recipeSlug }: { recipe: Recipe; recipeSlug: string }) {
  const { stepIndex, step, total, isFirst, isLast, nextStep, previousStep, goToStep } =
    useRecipeSteps(recipe)
  const activeUtterance = useRef<SpeechSynthesisUtterance | null>(null)
  const timerStorageKey = `cookbook:timers:v1:${recipeSlug}`
  const [stepTimers, setStepTimers] = useState<Record<number, StepTimerState>>(
    () => loadStepTimers(timerStorageKey, recipe),
  )
  const [isTimerModalOpen, setIsTimerModalOpen] = useState(false)
  const [timerHoursDraft, setTimerHoursDraft] = useState('0')
  const [timerMinutesDraft, setTimerMinutesDraft] = useState('0')
  const [timerSecondsDraft, setTimerSecondsDraft] = useState('0')
  const timer = stepTimers[stepIndex] ?? {
    duration: step?.timerSeconds ?? 0,
    remaining: step?.timerSeconds ?? 0,
    running: false,
    deadline: null,
    visible: false,
  }
  const stepIngredients = findIngredientsInStep(recipe.ingredients, step?.text ?? '')
  const [ingredientsOpen, setIngredientsOpen] = useState(true)
  const [onlyStepIngredients, setOnlyStepIngredients] = useState(false)
  const [infoCardOpen, setInfoCardOpen] = useState(() => !hasSeenInfo())
  useEffect(() => {
    markInfoSeen()
  }, [])
  const navigate = useNavigate();

  useEffect(() => {
    try {
      localStorage.setItem(timerStorageKey, JSON.stringify(stepTimers))
    } catch (error) {
      console.warn('Could not save timer state:', error)
    }
  }, [stepTimers, timerStorageKey])

  // Refresh displayed remaining time from deadlines; the deadline, not this interval, is authoritative.
  useEffect(() => {
    const interval = window.setInterval(() => {
      const now = Date.now()
      setStepTimers((current) => {
        let updated = false
        const next = { ...current }
        for (const [index, state] of Object.entries(current)) {
          if (!state.running || state.deadline === null) continue
          const remaining = Math.max(0, Math.ceil((state.deadline - now) / 1000))
          if (remaining === state.remaining) continue
          next[Number(index)] = {
            ...state,
            remaining,
            running: remaining > 0,
            deadline: remaining > 0 ? state.deadline : null,
          }
          updated = true
        }
        return updated ? next : current
      })
    }, 250)
    return () => window.clearInterval(interval)
  }, [])

  function updateTimer(updates: Partial<StepTimerState>) {
    setStepTimers((current) => {
      const currentTimer = current[stepIndex] ?? timer
      return {
        ...current,
        [stepIndex]: { ...currentTimer, ...updates },
      }
    })
  }

  function cancelReading() {
    activeUtterance.current = null
    if ('speechSynthesis' in window) window.speechSynthesis.cancel()
  }

  function goToNextStep() {
    cancelReading()
    setIsTimerModalOpen(false)
    nextStep()
  }

  function goToPreviousStep() {
    cancelReading()
    setIsTimerModalOpen(false)
    previousStep()
  }

  function showIngredients() {
    setIngredientsOpen(true)
    setOnlyStepIngredients(false)
    console.log('Ingredients shown')
  }

  function showStepIngredients() {
    setIngredientsOpen(true)
    setOnlyStepIngredients(true)
    console.log('Step ingredients shown')
  }

  function closeIngredients() {
    setIngredientsOpen(false)
    console.log('Ingredients hidden')
  }

  function showInfo() {
    setInfoCardOpen(true)
    console.log('Info shown')
  }

  function closeInfo() {
    setInfoCardOpen(false)
    console.log('Info hidden')
  }

  function startTimer() {
    cancelReading()
    if (timer.duration <= 0) {
      setTimerHoursDraft('0')
      setTimerMinutesDraft('0')
      setTimerSecondsDraft('0')
      setIsTimerModalOpen(true)
      return
    }
    const remaining = timer.remaining > 0 ? timer.remaining : timer.duration
    updateTimer({
      deadline: deadlineAfter(remaining),
      remaining,
      running: true,
      visible: true,
    })
    console.log('Timer started')
  }

  function pauseTimer() {
    cancelReading()
    const remaining = timer.deadline === null
      ? timer.remaining
      : secondsUntil(timer.deadline)
    updateTimer({ deadline: null, remaining, running: false })
    console.log('Timer paused')
  }

  function endTimer() {
    cancelReading()
    updateTimer({ deadline: null, running: false, remaining: 0, visible: false })
    console.log('Timer ended')
  }

  function restartTimer() {
    cancelReading()
    if (timer.duration <= 0) {
      setTimerHoursDraft('0')
      setTimerMinutesDraft('0')
      setTimerSecondsDraft('0')
      setIsTimerModalOpen(true)
      return
    }
    updateTimer({
      deadline: deadlineAfter(timer.duration),
      remaining: timer.duration,
      running: true,
      visible: true,
    })
    console.log('Timer restarted')
  }

  function confirmTimerDuration() {
    cancelReading()
    const hoursText = timerHoursDraft.trim()
    const minutesText = timerMinutesDraft.trim()
    const secondsText = timerSecondsDraft.trim()
    const validWholeNumber = (value: string) => /^\d+$/.test(value)

    if (
      !validWholeNumber(hoursText) ||
      !validWholeNumber(minutesText) ||
      !validWholeNumber(secondsText)
    ) {
      console.log('Enter whole numbers for hours, minutes, and seconds.')
      return
    }

    const hours = Number(hoursText)
    const minutes = Number(minutesText)
    const seconds = Number(secondsText)
    if (minutes > 59 || seconds > 59) {
      console.log('Minutes and seconds must be less than 60.')
      return
    }

    const duration = hours * 3600 + minutes * 60 + seconds
    if (!Number.isSafeInteger(duration) || duration <= 0) {
      console.log('Enter a duration greater than 0 seconds.')
      return
    }

    updateTimer({
      duration,
      remaining: duration,
      running: true,
      deadline: deadlineAfter(duration),
      visible: true,
    })
    setIsTimerModalOpen(false)
    console.log('Timer started')
  }

  function formatTimer(seconds: number) {
    const hours = Math.floor(seconds / 3600)
    const minutes = Math.floor(seconds / 60)
    const secs = seconds % 60
    if (hours > 0) {
      return `${hours}:${(minutes % 60).toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`
    }
    return `${minutes}:${secs.toString().padStart(2, '0')}`
  }

  function readCurrentStep() {
    cancelReading()
    if (!step) {
      console.log('There is no step to read.')
      return
    }

    if (!('speechSynthesis' in window) || typeof SpeechSynthesisUtterance === 'undefined') {
      console.log('Read-aloud is unavailable in this browser.')
      return
    }

    // Use the browser's built-in speech synthesis to read the current step aloud.
    const utterance = new SpeechSynthesisUtterance(
      `Step ${stepIndex + 1} of ${total}. ${step.text}`,
    )
    activeUtterance.current = utterance
    utterance.onend = () => {
      if (activeUtterance.current === utterance) {
        activeUtterance.current = null
        console.log(null)
      }
    }
    utterance.onerror = () => {
      if (activeUtterance.current === utterance) {
        activeUtterance.current = null
        console.log('Could not read this step aloud.')
      }
    }
    window.speechSynthesis.speak(utterance)
    console.log(`Reading step ${stepIndex + 1}`)
  }

  function stopReading() {
    cancelReading()
  }

  function stepsButtons(count: number) {
    return Array.from({ length: count }, (_, index) => (
      <button
        key={index}
        type="button"
        aria-label={`Go to step ${index + 1}`}
        aria-current={index === stepIndex ? 'step' : undefined}
        onClick={() => {
          cancelReading()
          setIsTimerModalOpen(false)
          goToStep(index)
        }}
        className={`h-1.5 flex-1 rounded-full transition-colors ${
          index === stepIndex ? 'bg-indigo-600' : 'bg-slate-200 hover:bg-slate-300'
        }`}
      />
    ))
  }

  // Connect each recognized phrase to the matching action in this recipe view.
  const demoCommandHandlers: Record<RecipeVoiceCommand, () => void> = {
    next: goToNextStep,
    back: goToPreviousStep,
    previous: goToPreviousStep,
    repeat: readCurrentStep,
    'read step': readCurrentStep,
    'stop reading': stopReading,
    'show ingredients': showIngredients,
    'open ingredients': showIngredients,
    'show relevant ingredients': showStepIngredients,
    'show step ingredients': showStepIngredients,
    'close ingredients': closeIngredients,
    'show info': showInfo,
    'open info': showInfo,
    'close info': closeInfo,
    'start timer': startTimer,
    'pause timer': pauseTimer,
    'end timer': endTimer,
    'stop timer': endTimer,
    'restart timer': restartTimer,
  }
  // The hook recognizes a phrase; these handlers decide what the recipe UI should do.
  const voice = useRecipeVoice((command) => demoCommandHandlers[command]())

  return (
    <>
      <div
        aria-hidden="true"
        className={`voice-wake-border${voice.isAwake ? ' voice-wake-border--active' : ''}`}
      />
      <main className="mx-auto flex max-w-xl flex-col gap-4 px-6 py-16">
        {infoCardOpen && (
          <div className="info-card info-card--shown inset-x-6 mx-auto max-w-[33rem]">
            <div className="flex justify-end">
              <button
                type="button"
                aria-label="Close welcome information"
                onClick={closeInfo}
                className="rounded p-1 hover:bg-slate-200"
              >
                <FaX size={24}/>
              </button>
            </div>
            <h1 className="text-3xl font-bold">Welcome to Hey Chef!</h1>
            <p className="mt-1 text-md py-2">
              Welcome to Hey Chef, your all in one hands-free cooking companion.
              Just say <b className="text-indigo-700">"Hey Chef"</b> to start using commands:
            </p>
              <ul className="list-disc pl-6 text-md">
                <li>Next</li>
                <li>Back</li>
                <li>Show Ingredients</li>
                <li>Show Step Ingredients</li>
                <li>Close Ingredients</li>
                <li>Start Timer <span className="text-slate-600">(Gets Step Time)</span></li>
                <li>Pause Timer</li>
                <li>Stop Timer</li>
                <li>Restart Timer</li>
              </ul>
              <div className="py-2">
                Try it by saying <b>"Hey Chef, Close Info"</b>
              </div>
          </div>
        )}
        
        <div className="flex flex-row">
          <div className="flex flex-row grow">
             <button
                type="button"
                aria-label="Back to home"
                onClick={(() => navigate('/'))}
                className="rounded p-1 bg-slate-100 hover:bg-slate-200"
              >
                <IoChevronBack size={36} color="#56606e" />
              </button>
          </div>
          <div className="flex flex-row justify-end grow">
            <button
                type="button"
                aria-label="Open info"
                onClick={showInfo}
                className="rounded p-1 bg-slate-100 hover:bg-slate-200"
              >
            <CgInfo size={36} />
            </button>
          </div>
        </div>

        <h1 className="text-3xl font-bold">{recipe.title}</h1>

        {timer.visible && (
          <section aria-label="Timer" className="rounded-lg border border-slate-200 p-4">
            <div className="flex items-center justify-between gap-4">
              <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Timer</h2>
              <output aria-live="polite" className="text-3xl font-bold tabular-nums">
                {formatTimer(timer.remaining)}
              </output>
            </div>
            <div className="mt-3 flex flex-wrap gap-2">
              <button type="button" onClick={startTimer} disabled={timer.running}
                className="rounded-lg bg-indigo-600 px-4 py-2 text-white disabled:opacity-40">
                Start
              </button>
              <button type="button" onClick={pauseTimer} disabled={!timer.running}
                className="rounded-lg border border-slate-300 px-4 py-2 disabled:opacity-40">
                Pause
              </button>
              <button type="button" onClick={restartTimer}
                className="rounded-lg border border-slate-300 px-4 py-2">
                Restart
              </button>
              <button type="button" onClick={endTimer}
                className="rounded-lg border border-rose-300 px-4 py-2 text-rose-700">
                End
              </button>
            </div>
          </section>
        )}

        <section aria-label="Ingredients" className="flex flex-col rounded-lg border border-slate-200">
          <div className="flex items-center justify-between gap-3 bg-slate-100 p-4">
            <h2 className="text-xl font-semibold">
              {onlyStepIngredients ? `Step ${stepIndex + 1} Ingredients` : 'Ingredients'}
            </h2>
            <button
              type="button"
              onClick={ingredientsOpen ? closeIngredients : showIngredients}
              aria-expanded={ingredientsOpen}
              className="rounded-lg border border-slate-300 px-4 py-2"
            >
              {ingredientsOpen ? 'Close ingredients' : 'Show ingredients'}
            </button>
          </div>
          <div
            inert={!ingredientsOpen}
            className={`grid transition-[grid-template-rows,opacity] duration-300 ease-in-out motion-reduce:transition-none ${
              ingredientsOpen ? 'grid-rows-[1fr] opacity-100' : 'grid-rows-[0fr] opacity-0'
            }`}
          >
            <div className="min-h-0 overflow-hidden">
              {onlyStepIngredients && stepIngredients.size === 0 && (
                <p className="p-4 text-slate-600">No ingredients are mentioned in this step.</p>
              )}
              <ul className="list-disc p-4 pl-6">
                {recipe.ingredients.map((ing, i) =>
                  onlyStepIngredients && !stepIngredients.has(i) ? null : stepIngredients.has(i) ? (
                    <li key={i} className="relative list-none">
                      <HiStar aria-hidden size={15} className="absolute -left-4 top-1" />
                      {formatIngredient(ing)}
                    </li>
                  ) : (
                    <li key={i}>{formatIngredient(ing)}</li>
                  ),
                )}
              </ul>
            </div>
          </div>
        </section>

        {step ? (
          <section className="flex flex-col gap-3 rounded-lg border border-slate-200 p-4">
            <div className="flex flex-row gap-1">
              {stepsButtons(total)}
            </div>
            <h2 className="text-lg font-semibold uppercase tracking-wide text-slate-500">
              Step {stepIndex + 1}
            </h2>
            <p className="text-2xl">{step.text}</p>
            <div className="flex flex-row gap-2 py-2">
              <button type="button" onClick={() => { goToPreviousStep(); console.log('previousStep() called') }} disabled={isFirst}
                className="rounded-lg bg-slate-200 px-4 py-2 flex grow justify-center hover:bg-slate-300 disabled:bg-slate-100">
                <FaAngleLeft />
              </button>
              <button type="button" onClick={() => { goToNextStep(); console.log('nextStep() called') }} disabled={isLast}
                className="rounded-lg bg-slate-200 px-4 py-2 flex grow justify-center hover:bg-slate-300 disabled:bg-slate-100">
                <FaAngleRight />
              </button>
            </div>
          </section>
        ) : (
          <p>This recipe has no steps.</p>
        )}

        {isTimerModalOpen && (
          <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/50 p-6">
            <form
              role="dialog"
              aria-modal="true"
              aria-labelledby="timer-duration-title"
              onSubmit={(event) => {
                event.preventDefault()
                confirmTimerDuration()
              }}
              className="flex w-full max-w-sm flex-col gap-4 rounded-xl bg-white p-6 shadow-xl"
            >
              <h2 id="timer-duration-title" className="text-xl font-semibold">
                Set timer duration
              </h2>
              <p className="text-sm text-slate-600">
                This step does not include a timer. Set a duration.
              </p>
              <div className="grid grid-cols-3 gap-3">
                <label htmlFor="timer-hours" className="flex flex-col gap-1 text-sm">
                  Hours
                  <input
                    id="timer-hours"
                    type="number"
                    min="0"
                    step="1"
                    autoFocus
                    value={timerHoursDraft}
                    onChange={(event) => setTimerHoursDraft(event.target.value)}
                    className="min-w-0 rounded-lg border border-slate-300 px-3 py-2"
                  />
                </label>
                <label htmlFor="timer-minutes" className="flex flex-col gap-1 text-sm">
                  Minutes
                  <input
                    id="timer-minutes"
                    type="number"
                    min="0"
                    max="59"
                    step="1"
                    value={timerMinutesDraft}
                    onChange={(event) => setTimerMinutesDraft(event.target.value)}
                    className="min-w-0 rounded-lg border border-slate-300 px-3 py-2"
                  />
                </label>
                <label htmlFor="timer-seconds" className="flex flex-col gap-1 text-sm">
                  Seconds
                  <input
                    id="timer-seconds"
                    type="number"
                    min="0"
                    max="59"
                    step="1"
                    value={timerSecondsDraft}
                    onChange={(event) => setTimerSecondsDraft(event.target.value)}
                    className="min-w-0 rounded-lg border border-slate-300 px-3 py-2"
                  />
                </label>
              </div>
              <div className="flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setIsTimerModalOpen(false)}
                  className="rounded-lg border border-slate-300 px-4 py-2"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="rounded-lg bg-indigo-600 px-4 py-2 text-white"
                >
                  Start timer
                </button>
              </div>
            </form>
          </div>
        )}
      </main>
    </>
  )
}

export default function RecipePage() {
  const { slug } = useParams()
  const recipes = useRecipes()
  const recipe = recipes.find((r) => r.slug === slug)

  if (!recipe) {
    return (
      <main className="mx-auto max-w-xl px-6 py-16">
        <p>Recipe not found.</p>
        <Link to="/" className="text-indigo-600 underline">Back to cookbook</Link>
      </main>
    )
  }

  return <RecipeView key={recipe.slug} recipe={recipe} recipeSlug={recipe.slug} />
}