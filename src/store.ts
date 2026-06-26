import { defineStore } from "pinia";
import { ref } from "vue";
import type { FileInfo, PacketInfo, PacketFilter, TsharkInfo } from "./types";
import * as api from "./api";

export const useStore = defineStore("app", () => {
  const tsharkInfo = ref<TsharkInfo | null>(null);
  const fileInfo = ref<FileInfo | null>(null);
  const loading = ref(false);
  const error = ref<string | null>(null);
  const selectedPacket = ref<PacketInfo | null>(null);
  const packets = ref<PacketInfo[]>([]);
  const totalPackets = ref(0);
  const currentPage = ref(1);
  const pageSize = ref(500);
  const currentFilter = ref<PacketFilter | null>(null);

  async function initTshark() {
    try {
      tsharkInfo.value = await api.checkTshark();
    } catch (e) {
      tsharkInfo.value = { path: null, version: null, found: false };
    }
  }

  async function openPcap(path: string) {
    loading.value = true;
    error.value = null;
    try {
      fileInfo.value = await api.openFile(path);
      currentPage.value = 1;
      currentFilter.value = null;
      await loadPackets();
    } catch (e: any) {
      error.value = String(e);
      fileInfo.value = null;
    } finally {
      loading.value = false;
    }
  }

  async function loadPackets() {
    if (!fileInfo.value) return;
    try {
      const result = await api.getPacketList(
        { page: currentPage.value, page_size: pageSize.value },
        currentFilter.value || undefined,
      );
      packets.value = result.packets;
      totalPackets.value = result.total;
    } catch (e: any) {
      error.value = String(e);
    }
  }

  async function changePage(page: number) {
    currentPage.value = page;
    await loadPackets();
  }

  async function applyFilter(filter: PacketFilter | null) {
    currentFilter.value = filter;
    currentPage.value = 1;
    await loadPackets();
  }

  function selectPacket(p: PacketInfo | null) {
    selectedPacket.value = p;
  }

  function clearFile() {
    fileInfo.value = null;
    packets.value = [];
    totalPackets.value = 0;
    selectedPacket.value = null;
    currentFilter.value = null;
    currentPage.value = 1;
  }

  return {
    tsharkInfo,
    fileInfo,
    loading,
    error,
    selectedPacket,
    packets,
    totalPackets,
    currentPage,
    pageSize,
    currentFilter,
    initTshark,
    openPcap,
    loadPackets,
    changePage,
    applyFilter,
    selectPacket,
    clearFile,
  };
});
