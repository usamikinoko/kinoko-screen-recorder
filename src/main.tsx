import { createRoot } from 'react-dom/client'
import { App as AntApp, ConfigProvider } from 'antd'
import zhCN from 'antd/locale/zh_CN'
import 'antd/dist/reset.css'
import App from './app/App'
import './styles.css'

const theme = {
  token: {
    colorPrimary: '#e5484d',
    colorInfo: '#e5484d',
    colorError: '#e5484d',
    colorSuccess: '#3f9b6b',
    colorWarning: '#d98a1f',
    colorText: '#171717',
    colorTextSecondary: '#7a7770',
    colorBorder: '#e3dfd7',
    colorBorderSecondary: '#ece9e2',
    colorBgContainer: '#ffffff',
    colorBgElevated: '#ffffff',
    colorBgMask: 'rgba(20, 20, 20, 0.35)',
    borderRadius: 8,
    borderRadiusSM: 7,
    controlHeight: 30,
    controlHeightSM: 26,
    fontSize: 14,
    fontFamily: '"Segoe UI Variable", "Segoe UI", "Microsoft YaHei UI", system-ui, sans-serif',
    lineWidth: 1,
    motionDurationMid: '0.16s',
    boxShadowSecondary: '0 10px 30px rgba(20, 20, 20, 0.14)',
  },
  components: {
    Segmented: {
      trackBg: '#f1efe9',
      itemSelectedBg: '#ffffff',
      itemColor: '#7b7871',
      itemHoverColor: '#171717',
      itemSelectedColor: '#171717',
      itemHoverBg: 'rgba(0, 0, 0, 0.04)',
      trackPadding: 2,
    },
    Button: {
      fontWeight: 550,
      primaryShadow: 'none',
      defaultShadow: 'none',
      dangerShadow: 'none',
    },
  },
}

createRoot(document.getElementById('root')!).render(
  <ConfigProvider locale={zhCN} theme={theme}>
    <AntApp>
      <App />
    </AntApp>
  </ConfigProvider>,
)
