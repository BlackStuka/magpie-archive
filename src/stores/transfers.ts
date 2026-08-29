import { create } from "zustand";

export type TransferState = "pending" | "transferring" | "completed" | "failed";

export interface TransferSummary {
  id: string;
  displayName: string;
  progress: number;
  state: TransferState;
}

interface TransfersState {
  transfers: TransferSummary[];
  replaceTransfers: (transfers: TransferSummary[]) => void;
}

export const useTransfersStore = create<TransfersState>((set) => ({
  transfers: [],
  replaceTransfers: (transfers) => set({ transfers }),
}));
