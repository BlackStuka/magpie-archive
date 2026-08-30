export const resources = {
  zh: {
    translation: {
      app: {
        name: "鹊桥",
        tagline: "让文件安全地跨过局域网",
      },
      nav: {
        devices: "附近设备",
        history: "传输记录",
        settings: "设置",
      },
      actions: {
        checkBridge: "检查基础链路",
        checking: "检查中…",
        clear: "清除",
        switchLanguage: "Switch to English",
        switchTheme: "切换明暗主题",
      },
      drop: {
        title: "把文件拖到这里",
        activeTitle: "松开即可加入发送列表",
        description: "当前阶段验证 Tauri 原生拖拽链路；正式发送将在 M2a 接入。",
        desktopOnly: "请在 Magpie 桌面窗口中测试文件拖入",
        selected: "已识别 {{count}} 个文件",
      },
      devices: {
        title: "附近设备",
        description: "同一网络中的 Magpie 设备会显示在这里",
        emptyTitle: "还没有发现设备",
        emptyDescription:
          "mDNS 发现将在 M1 接入，目前先完成桌面外壳与前后端基础链路。",
      },
      status: {
        title: "开发状态",
        milestone: "M0.5 · 协议与安全基线",
        bridge: "Rust IPC",
        bridgeConnected: "已连接",
        bridgePreview: "浏览器预览",
        bridgeError: "连接失败",
        dragDrop: "原生文件拖拽",
        dragDropReady: "监听已就绪",
        protocol: "协议版本",
        identity: "设备 ID",
        secureService: "安全服务",
        platform: "运行平台",
        version: "应用版本",
      },
    },
  },
  en: {
    translation: {
      app: {
        name: "Magpie",
        tagline: "Move files safely across your local network",
      },
      nav: {
        devices: "Nearby",
        history: "History",
        settings: "Settings",
      },
      actions: {
        checkBridge: "Check app bridge",
        checking: "Checking…",
        clear: "Clear",
        switchLanguage: "切换到中文",
        switchTheme: "Toggle color theme",
      },
      drop: {
        title: "Drop files here",
        activeTitle: "Release to add these files",
        description:
          "This milestone validates Tauri's native drag-and-drop path. Sending arrives in M2a.",
        desktopOnly: "Test file dropping in the Magpie desktop window",
        selected: "{{count}} files recognized",
      },
      devices: {
        title: "Nearby devices",
        description: "Magpie devices on this network will appear here",
        emptyTitle: "No devices yet",
        emptyDescription:
          "mDNS discovery arrives in M1. M0 establishes the desktop shell and frontend/backend bridge.",
      },
      status: {
        title: "Development status",
        milestone: "M0.5 · Protocol and security baseline",
        bridge: "Rust IPC",
        bridgeConnected: "Connected",
        bridgePreview: "Browser preview",
        bridgeError: "Unavailable",
        dragDrop: "Native file drop",
        dragDropReady: "Listener ready",
        protocol: "Protocol",
        identity: "Device ID",
        secureService: "Secure service",
        platform: "Platform",
        version: "App version",
      },
    },
  },
} as const;
