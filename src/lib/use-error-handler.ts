"use client"

import { useState, useCallback } from "react"

interface ErrorDetails {
  message: string
  code?: string
  timestamp?: string
  stack?: string
  context?: Record<string, any>
  requestId?: string
}

interface UseErrorHandlerReturn {
  error: ErrorDetails | null
  isErrorModalOpen: boolean
  showError: (error: ErrorDetails | Error | string) => void
  clearError: () => void
  closeErrorModal: () => void
}

export function useErrorHandler(): UseErrorHandlerReturn {
  const [error, setError] = useState<ErrorDetails | null>(null)
  const [isErrorModalOpen, setIsErrorModalOpen] = useState(false)

  const showError = useCallback((errorInput: ErrorDetails | Error | string) => {
    let errorDetails: ErrorDetails

    if (typeof errorInput === "string") {
      errorDetails = {
        message: errorInput,
        timestamp: new Date().toISOString(),
      }
    } else if (errorInput instanceof Error) {
      errorDetails = {
        message: errorInput.message,
        stack: errorInput.stack,
        timestamp: new Date().toISOString(),
      }
    } else {
      errorDetails = {
        ...errorInput,
        timestamp: errorInput.timestamp || new Date().toISOString(),
      }
    }

    setError(errorDetails)
    setIsErrorModalOpen(true)
  }, [])

  const clearError = useCallback(() => {
    setError(null)
    setIsErrorModalOpen(false)
  }, [])

  const closeErrorModal = useCallback(() => {
    setIsErrorModalOpen(false)
  }, [])

  return {
    error,
    isErrorModalOpen,
    showError,
    clearError,
    closeErrorModal,
  }
}
