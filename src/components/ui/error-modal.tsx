"use client"

import { useState } from "react"
import { AlertTriangle, ChevronDown, ChevronUp, Copy, X, RefreshCw } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import { ScrollArea } from "@/components/ui/scroll-area"
import { Badge } from "@/components/ui/badge"
import { cn } from "@/lib/utils"

interface ErrorDetails {
  message: string
  code?: string
  timestamp?: string
  stack?: string
  context?: Record<string, any>
  requestId?: string
}

interface ErrorModalProps {
  isOpen: boolean
  onClose: () => void
  title?: string
  description?: string
  error?: ErrorDetails
  onRetry?: () => void
  severity?: "error" | "warning" | "info"
}

export function ErrorModal({
  isOpen,
  onClose,
  title = "Something went wrong",
  description = "We encountered an unexpected error. Please try again or contact support if the problem persists.",
  error,
  onRetry,
  severity = "error",
}: ErrorModalProps) {
  const [showTechnicalDetails, setShowTechnicalDetails] = useState(false)
  const [copied, setCopied] = useState(false)

  const handleCopyDetails = async () => {
    if (!error) return

    const technicalInfo = {
      message: error.message,
      code: error.code,
      timestamp: error.timestamp || new Date().toISOString(),
      stack: error.stack,
      context: error.context,
      requestId: error.requestId,
    }

    try {
      await navigator.clipboard.writeText(JSON.stringify(technicalInfo, null, 2))
      setCopied(true)
      setTimeout(() => setCopied(false), 2000)
    } catch (err) {
      console.error("Failed to copy to clipboard:", err)
    }
  }

  const getSeverityIcon = () => {
    switch (severity) {
      case "warning":
        return <AlertTriangle className="h-6 w-6 text-yellow-500" />
      case "info":
        return <AlertTriangle className="h-6 w-6 text-blue-500" />
      default:
        return <AlertTriangle className="h-6 w-6 text-destructive" />
    }
  }

  const getSeverityColor = () => {
    switch (severity) {
      case "warning":
        return "text-yellow-600 dark:text-yellow-400"
      case "info":
        return "text-blue-600 dark:text-blue-400"
      default:
        return "text-destructive"
    }
  }

  return (
    <Dialog open={isOpen} onOpenChange={onClose}>
      <DialogContent className="sm:max-w-[500px] max-h-[90vh] flex flex-col">
        <DialogHeader className="flex-shrink-0">
          <div className="flex items-center gap-3">
            {getSeverityIcon()}
            <div className="flex-1">
              <DialogTitle className={cn("text-lg font-semibold", getSeverityColor())}>{title}</DialogTitle>
              <DialogDescription className="mt-1 text-sm text-muted-foreground">{description}</DialogDescription>
            </div>
          </div>
        </DialogHeader>

        <div className="flex-1 overflow-hidden">
          {/* User-friendly error message */}
          {error?.message && (
            <div className="mb-4 p-3 bg-muted/50 rounded-lg border">
              <p className="text-sm font-medium text-foreground">{error.message}</p>
              {error.code && (
                <Badge variant="outline" className="mt-2 text-xs">
                  Error Code: {error.code}
                </Badge>
              )}
            </div>
          )}

          {/* Technical details section */}
          {error && (
            <Collapsible open={showTechnicalDetails} onOpenChange={setShowTechnicalDetails} className="space-y-2">
              <CollapsibleTrigger asChild>
                <Button
                  variant="ghost"
                  size="sm"
                  className="w-full justify-between p-2 h-auto text-xs text-muted-foreground hover:text-foreground"
                >
                  <span>Technical Details</span>
                  {showTechnicalDetails ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
                </Button>
              </CollapsibleTrigger>

              <CollapsibleContent className="space-y-3">
                <div className="flex items-center justify-between">
                  <span className="text-xs font-medium text-muted-foreground">Debug Information</span>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={handleCopyDetails}
                    className="h-7 px-2 text-xs bg-transparent"
                  >
                    <Copy className="h-3 w-3 mr-1" />
                    {copied ? "Copied!" : "Copy"}
                  </Button>
                </div>

                <ScrollArea className="h-[200px] w-full rounded-md border bg-muted/30 p-3">
                  <div className="space-y-3 text-xs font-mono">
                    {error.timestamp && (
                      <div>
                        <span className="text-muted-foreground">Timestamp:</span>
                        <div className="text-foreground mt-1">{error.timestamp}</div>
                      </div>
                    )}

                    {error.requestId && (
                      <div>
                        <span className="text-muted-foreground">Request ID:</span>
                        <div className="text-foreground mt-1">{error.requestId}</div>
                      </div>
                    )}

                    {error.context && (
                      <div>
                        <span className="text-muted-foreground">Context:</span>
                        <pre className="text-foreground mt-1 whitespace-pre-wrap break-all">
                          {JSON.stringify(error.context, null, 2)}
                        </pre>
                      </div>
                    )}

                    {error.stack && (
                      <div>
                        <span className="text-muted-foreground">Stack Trace:</span>
                        <pre className="text-foreground mt-1 whitespace-pre-wrap break-all text-[10px] leading-tight">
                          {error.stack}
                        </pre>
                      </div>
                    )}
                  </div>
                </ScrollArea>
              </CollapsibleContent>
            </Collapsible>
          )}
        </div>

        {/* Action buttons */}
        <div className="flex flex-col-reverse sm:flex-row gap-2 pt-4 border-t flex-shrink-0">
          <Button variant="outline" onClick={onClose} className="flex-1 sm:flex-none bg-transparent">
            <X className="h-4 w-4 mr-2" />
            Close
          </Button>
          {onRetry && (
            <Button
              onClick={() => {
                onRetry()
                onClose()
              }}
              className="flex-1 sm:flex-none"
            >
              <RefreshCw className="h-4 w-4 mr-2" />
              Try Again
            </Button>
          )}
        </div>
      </DialogContent>
    </Dialog>
  )
}
