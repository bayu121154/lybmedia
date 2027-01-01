import fs from 'node:fs'
const app = 'src-tauri/gen/android/app'
const java = app + '/src/main/java'
const found = fs.readdirSync(java, { recursive: true }).find((f) => f.endsWith('MainActivity.kt'))
const dir = java + '/' + found.replace('MainActivity.kt', '')
const pack = fs.readFileSync(java + '/' + found, 'utf8').match(/^package (.*)$/m)[1]
for (const name of ['MainActivity.kt', 'PlayService.kt', 'Eq.kt'])
  fs.writeFileSync(dir + name, fs.readFileSync('native/' + name, 'utf8').replace('__PACKAGE__', pack))

const file = app + '/src/main/AndroidManifest.xml'
const permissions = ['FOREGROUND_SERVICE', 'FOREGROUND_SERVICE_MEDIA_PLAYBACK', 'WAKE_LOCK']
  .map((p) => `<uses-permission android:name="android.permission.${p}" />`).join('\n    ')
const service = `<service android:name=".PlayService" android:exported="true" android:foregroundServiceType="mediaPlayback">
            <intent-filter><action android:name="androidx.media3.session.MediaSessionService" /></intent-filter>
        </service>
    </application>`
fs.writeFileSync(file, fs.readFileSync(file, 'utf8')
  .replace('<application', permissions + '\n    <application')
  .replace('</application>', service))

const opener = `<intent-filter>
                <action android:name="android.intent.action.VIEW" />
                <category android:name="android.intent.category.DEFAULT" />
                <category android:name="android.intent.category.BROWSABLE" />
                <data android:scheme="content" />
                <data android:scheme="file" />
                <data android:mimeType="audio/*" />
                <data android:mimeType="application/ogg" />
            </intent-filter>
        </activity>`
fs.writeFileSync(file, fs.readFileSync(file, 'utf8').replace('</activity>', opener))
fs.appendFileSync(app + '/build.gradle.kts', `
dependencies {
    implementation("androidx.media3:media3-exoplayer:1.4.1")
    implementation("androidx.media3:media3-session:1.4.1")
    implementation("com.google.guava:guava:33.3.1-android")
}
`)
