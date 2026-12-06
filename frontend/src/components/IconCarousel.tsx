/**
 * File:           IconCarousel.tsx
 * Description:    Renders carousel of compatible sites
 * Programmer:     Sean Crosby
 * Created:        12/6/2026
 * Last revised:   12/6/2026
 *
 * Preconditions:  n/a
 * Postconditions: Renders carousel of icon links for compatible sites
 * Errors:         n/a
 */

export function IconCarousel() {
    return (
    <div className="flex w-full flex-row flex-nowrap items-center gap-4 py-5">
        <a  
            href="https://www.delish.com"
            target="_blank"
            rel="noopener noreferrer"
            className="min-w-0 flex-1">
            <img
                src="/img/delish.png"
                onMouseEnter={(e) => { e.currentTarget.src = '/img/delish_active.png' }}
                onMouseLeave={(e) => { e.currentTarget.src = '/img/delish.png' }}
                className="min-w-0 flex-1 object-contain"
                alt="Delish"/>
        </a>
        <a  
            href="https://www.allrecipes.com"
            target="_blank"
            rel="noopener noreferrer"
            className="min-w-0 flex-1">
            <img
                src="/img/allrecipes.png"
                onMouseEnter={(e) => { e.currentTarget.src = '/img/allrecipes_active.png' }}
                onMouseLeave={(e) => { e.currentTarget.src = '/img/allrecipes.png' }}
                className="min-w-0 flex-1 object-contain"
                alt="Allrecipes"/>
        </a>
        <a  
            href="https://www.seriouseats.com"
            target="_blank"
            rel="noopener noreferrer"
            className="min-w-0 flex-1">
            <img
                src="/img/seriouseats.png"
                onMouseEnter={(e) => { e.currentTarget.src = '/img/seriouseats_active.png' }}
                onMouseLeave={(e) => { e.currentTarget.src = '/img/seriouseats.png' }}
                className="min-w-0 flex-1 object-contain"
                alt="Serious Eats"/>
        </a>
        <a  
            href="https://www.bonappetit.com"
            target="_blank"
            rel="noopener noreferrer"
            className="min-w-0 flex-1">
            <img
                src="/img/bonappetit.png"
                onMouseEnter={(e) => { e.currentTarget.src = '/img/bonappetit_active.png' }}
                onMouseLeave={(e) => { e.currentTarget.src = '/img/bonappetit.png' }}
                className="min-w-0 flex-1 object-contain"
                alt="Bon Appetit"/>
        </a>
        <a  
            href="https://www.foodnetwork.com"
            target="_blank"
            rel="noopener noreferrer"
            className="min-w-0 flex-1">
            <img
                src="/img/foodnetwork.png"
                onMouseEnter={(e) => { e.currentTarget.src = '/img/foodnetwork_active.png' }}
                onMouseLeave={(e) => { e.currentTarget.src = '/img/foodnetwork.png' }}
                className="min-w-0 flex-1 object-contain"
                alt="Food Network"/>
        </a>
    </div>
);}