import { useState, useEffect, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  toggleFlashlight,
  getBrightnessInfo,
  BrightnessInfo,
} from "../services/flashlight";

export function useFlashlight() {
  const [isOn, setIsOn] = useState(false);
  const [brightnessInfo, setBrightnessInfo] = useState<BrightnessInfo>({
    current: null,
    supported: true,
    message: "",
  });
  useEffect(() => {
    getBrightnessInfo().then(setBrightnessInfo).catch(() => {});

    const unlisten = listen<boolean>("flashlight-changed", (event) => {
      setIsOn(event.payload);
    });

    return () => {
      unlisten.then((fn) => fn()).catch(() => {});
    };
  }, []);

  const toggle = useCallback(async () => {
    setIsOn((prev) => !prev);
    try {
      await toggleFlashlight();
      const info = await getBrightnessInfo();
      setBrightnessInfo(info);
    } catch (e) {
      setIsOn((prev) => !prev);
      console.error("Toggle failed:", e);
    }
  }, []);

  return {
    isOn,
    brightnessInfo,
    toggle,
  };
}
