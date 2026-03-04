use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    view! {
        <div class="max-w-4xl mx-auto py-10">

            // --- Top Section: Photo + Bio ---
            <div class="flex gap-8 items-start mb-10 pb-10 border-b border-gray-200">
                <img
                    src="assets/me.jpg"
                    alt="Thorsten Fey"
                    class="w-40 h-48 object-cover rounded-xl shadow-md flex-shrink-0"
                />
                <div class="flex flex-col gap-4">
                    <h1 class="text-3xl font-semibold text-gray-800">"Hi, I'm Thorsten Fey."</h1>
                    <p class="text-gray-700 leading-relaxed">
                        "I am an IT professional with strong experience in technical support, "
                        "troubleshooting, and working with complex systems in international environments."
                    </p>
                    <blockquote class="border-l-4 border-blue-400 pl-4 py-2 bg-gray-50 rounded-r-lg">
                        <p class="text-gray-600 italic leading-relaxed">
                            "For many years, I worked across Linux and Windows ecosystems. "
                            "My journey is now actively transitioning into software development."
                        </p>
                    </blockquote>
                </div>
            </div>

            // --- Bottom Section: Three Cards ---
            <div class="grid grid-cols-3 gap-6">

                // Card 1: My Dev Focus
                <div class="bg-blue-50 rounded-xl p-6 flex flex-col gap-4">
                    <h2 class="text-lg font-bold text-blue-700">"</> 🚀 My Dev Focus"</h2>
                    <p class="text-gray-700 text-sm leading-relaxed">
                        "My structured, hands-on, self-taught journey centers on backend and full-stack expertise."
                    </p>
                    <hr class="border-gray-300"/>
                    <div class="flex flex-wrap gap-2">
                        <Tag label="☕ Java/Spring Boot" color="orange"/>
                        <Tag label="🔧 Rust" color="red"/>
                        <Tag label="🗄 PostgreSQL" color="blue"/>
                        <Tag label="🅰 Angular/TypeScript" color="red"/>
                        <Tag label="🐧 Linux/Fedora" color="gray"/>
                        <Tag label="🐳 Podman/Docker" color="blue"/>
                    </div>
                </div>

                // Card 2: Mentality & Mission
                <div class="bg-green-50 rounded-xl p-6 flex flex-col gap-4">
                    <h2 class="text-lg font-bold text-green-700">"🚀 Mentality & Mission"</h2>
                    <p class="text-gray-700 text-sm leading-relaxed">
                        "I follow clean code principles, build practical projects, and document my progress "
                        "to help others start or grow in tech. Everything is broken down clearly for beginners "
                        "and career-changers."
                    </p>
                    <hr class="border-gray-300"/>
                    <p class="text-green-700 font-semibold italic text-sm">
                        "\"Step by step, steady progress — that's the mission.\""
                    </p>
                </div>

                // Card 3: Professional Strengths
                <div class="bg-yellow-50 rounded-xl p-6 flex flex-col gap-4">
                    <h2 class="text-lg font-bold text-yellow-700">"🌍 Professional Strengths"</h2>
                    <div class="flex flex-col gap-3 text-sm text-gray-700 leading-relaxed">
                        <p>
                            <span class="font-semibold">"Analytical Thinking: "</span>
                            "Bringing a structured mindset and motivation to improve every day."
                        </p>
                        <p>
                            <span class="font-semibold">"International Collaboration: "</span>
                            "My experience helps me collaborate in diverse teams and adapt quickly to new tools and technologies."
                        </p>
                        <p>
                            <span class="font-semibold">"Future Goal: "</span>
                            "Combining my strong IT support background with a growing foundation in backend development for development-focused roles."
                        </p>
                    </div>
                </div>

            </div>
        </div>
    }
}

#[component]
fn Tag(label: &'static str, color: &'static str) -> impl IntoView {
    let class = match color {
        "orange" => "bg-orange-100 text-orange-700 border border-orange-200 px-3 py-1 rounded-full text-xs font-medium",
        "red"    => "bg-red-100 text-red-700 border border-red-200 px-3 py-1 rounded-full text-xs font-medium",
        "blue"   => "bg-blue-100 text-blue-700 border border-blue-200 px-3 py-1 rounded-full text-xs font-medium",
        "gray"   => "bg-gray-100 text-gray-700 border border-gray-200 px-3 py-1 rounded-full text-xs font-medium",
        _        => "bg-gray-100 text-gray-700 border border-gray-200 px-3 py-1 rounded-full text-xs font-medium",
    };
    view! {
        <span class=class>{label}</span>
    }
}