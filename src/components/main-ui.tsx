"use client"

import { useState } from "react"
import { motion } from "framer-motion"
import { Home, Settings, Users, BarChart3, FileText, Menu } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"

const sidebarOptions = [
  { id: "dashboard", label: "Dashboard", icon: Home },
  { id: "analytics", label: "Analytics", icon: BarChart3 },
  { id: "users", label: "Users", icon: Users },
  { id: "documents", label: "Documents", icon: FileText },
  { id: "settings", label: "Settings", icon: Settings },
]

const contentData = {
  dashboard: {
    title: "Dashboard",
    description: "Main overview and metrics",
    content: "Key metrics, recent activity, and quick actions would be displayed here with charts and widgets.",
  },
  analytics: {
    title: "Analytics",
    description: "Data insights and reports",
    content: "Interactive charts, performance metrics, and detailed analytics would be shown in this section.",
  },
  users: {
    title: "Users",
    description: "Account and permission management",
    content: "User accounts, permissions, activity logs, and administrative tools would be available here.",
  },
  documents: {
    title: "Documents",
    description: "File storage and management",
    content: "Document upload, organization, search, and collaboration features would be implemented here.",
  },
  settings: {
    title: "Settings",
    description: "Application configuration",
    content: "System preferences, integrations, and configuration options would be managed in this area.",
  },
}

export function MainUI() {
  const [selectedOption, setSelectedOption] = useState("dashboard")
  const [sidebarOpen, setSidebarOpen] = useState(true)

  const currentContent = contentData[selectedOption as keyof typeof contentData]

  return (
    <div className="h-full w-full bg-background flex overflow-hidden">
      {/* Sidebar */}
      <motion.div
        className={`${sidebarOpen ? "w-48" : "w-12"} transition-all duration-300 bg-sidebar border-r border-sidebar-border flex-shrink-0`}
        initial={{ x: -20, opacity: 0 }}
        animate={{ x: 0, opacity: 1 }}
        transition={{ duration: 0.4 }}
      >
        <div className="p-3 h-full flex flex-col">
          <div className="flex items-center justify-between mb-4">
            <h1 className={`font-bold text-sidebar-foreground transition-all ${sidebarOpen ? "text-base" : "text-xs"}`}>
              {sidebarOpen ? "Application" : "App"}
            </h1>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => setSidebarOpen(!sidebarOpen)}
              className="text-sidebar-foreground hover:bg-sidebar-accent h-6 w-6 p-0"
            >
              <Menu className="h-3 w-3" />
            </Button>
          </div>

          <nav className="space-y-1 flex-1">
            {sidebarOptions.map((option, index) => {
              const Icon = option.icon
              const isSelected = selectedOption === option.id

              return (
                <motion.div
                  key={option.id}
                  initial={{ opacity: 0, x: -10 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ delay: index * 0.05 }}
                >
                  <Button
                    variant={isSelected ? "default" : "ghost"}
                    size="sm"
                    className={`w-full justify-start h-8 ${
                      isSelected
                        ? "bg-sidebar-primary text-sidebar-primary-foreground"
                        : "text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground"
                    }`}
                    onClick={() => setSelectedOption(option.id)}
                  >
                    <Icon className={`h-3 w-3 ${sidebarOpen ? "mr-2" : ""}`} />
                    {sidebarOpen && <span className="text-xs">{option.label}</span>}
                  </Button>
                </motion.div>
              )
            })}
          </nav>
        </div>
      </motion.div>

      {/* Main Content */}
      <div className="flex-1 p-4 overflow-auto">
        <motion.div
          className="h-full space-y-3"
          key={selectedOption}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.3 }}
        >
          <div className="space-y-1">
            <h1 className="text-lg font-bold text-foreground">{currentContent.title}</h1>
            <p className="text-xs text-muted-foreground">{currentContent.description}</p>
          </div>

          <Card className="flex-1">
            <CardHeader className="pb-3">
              <CardTitle className="text-sm">Content Area</CardTitle>
              <CardDescription className="text-xs">Dynamic content based on selection</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3">
              <p className="text-sm text-foreground leading-relaxed">{currentContent.content}</p>

              <div className="p-3 bg-muted rounded-lg">
                <h3 className="text-sm font-medium text-foreground mb-1">Placeholder Content</h3>
                <p className="text-xs text-muted-foreground">
                  Specific functionality for "{currentContent.title}" would be implemented here with forms, tables,
                  charts, or other relevant components.
                </p>
              </div>
            </CardContent>
          </Card>
        </motion.div>
      </div>
    </div>
  )
}
