import { createApp } from 'vue'
import App from './App.vue'
import { followLastInput } from './lastInput'
import './style.css'
import './textures.css'

followLastInput()
createApp(App).mount('#app')
