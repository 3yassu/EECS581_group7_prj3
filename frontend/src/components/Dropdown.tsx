/**
 * File:           IconCarousel.tsx
 * Description:    Dynamic dropdown rendering function
 * Programmer:     Sean Crosby
 * Created:        12/5/2026
 * Last revised:   12/5/2026
 *
 * Preconditions:  n/a
 * Postconditions: Returns a dropdown based on parameters: label, defaultOpen (optional)
 * Errors:         Missing required parameter - rendering fails
 */

import type { ReactNode } from 'react'
import { IoChevronDown } from 'react-icons/io5'

type DropdownProps = {
  label: ReactNode
  children: ReactNode
  defaultOpen?: boolean
}

export default function Dropdown({ label, children, defaultOpen = false }: DropdownProps) {
  return (
    <details open={defaultOpen} className="group rounded-lg border border-slate-200">
      <summary className="flex cursor-pointer list-none items-center justify-between px-4 py-3 font-medium hover:bg-slate-50 [&::-webkit-details-marker]:hidden">
        {label}
        <IoChevronDown aria-hidden="true" className="transition-transform group-open:rotate-180" />
      </summary>
      <div className="border-t border-slate-200 p-2">{children}</div>
    </details>
  )
}
