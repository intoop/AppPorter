import { toast } from "svelte-sonner";

export function showError(error: unknown) {
    toast.error("Error", {
        description: String(error),
        duration: Infinity,
    });
}
