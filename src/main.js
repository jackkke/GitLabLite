import { createApp, h } from "vue";
import {
  NDialogProvider,
  NMessageProvider,
  NNotificationProvider,
} from "naive-ui";
import App from "./App.vue";

const app = createApp({
  render() {
    return h(
      NDialogProvider,
      null,
      {
        default: () =>
          h(
            NMessageProvider,
            null,
            {
              default: () =>
                h(
                  NNotificationProvider,
                  null,
                  { default: () => h(App) }
                ),
            }
          ),
      }
    );
  },
});

app.mount("#app");