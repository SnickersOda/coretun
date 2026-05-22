import { create } from 'zustand';
import { ConnectionStatus, TrafficStats } from '@/lib/api';

interface ConnectionStore {
  status: ConnectionStatus | null;
  traffic: TrafficStats | null;
  setStatus: (status: ConnectionStatus) => void;
  setTraffic: (traffic: TrafficStats) => void;
}

export const useConnectionStore = create<ConnectionStore>((set) => ({
  status: null,
  traffic: null,
  setStatus: (status) => set({ status }),
  setTraffic: (traffic) => set({ traffic }),
}));
