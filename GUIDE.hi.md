# Svara • Windows x64 private beta 0.5

Svara.exe को सीधे चलाएँ। Windows 10/11 x64 और Microsoft Edge WebView2 Runtime चाहिए। कोई मॉडल, Python या API key अलग से नहीं चाहिए। यह unsigned स्थानीय बिल्ड है। अभी इसका नाम और लोगो शुरुआती प्रोडक्ट के लिए हैं।

## स्पीच मॉडल

**Hindi + English** और **Hinglish · ABC** चुनें। ऐप के साथ SvaraSpeech फ़ोल्डर होने पर Whisper Hindi2Hinglish Apex सीधे रोमन लिपि में लिखता है। इसीलिए Original भी रोमन होगा। Clean में फ़िलर, दोहराव और समय जैसे हिस्से सुधरते हैं। साफ़ वाक्य में दोनों एक जैसे हो सकते हैं।

तेज़ परिणाम के लिए Settings में Hindi + English → Akshar · Lite चुनें। As spoken या English-only पर ऐप अपने आप Akshar चलाता है। हिंदी लिपि के लिए रिकॉर्ड करने से पहले As spoken चुनें। मॉडल बदलने से पुराना ऑडियो दोबारा प्रोसेस नहीं होता। SvaraSpeech और SvaraAI को Svara.exe के पास ही रखें। अलग मशीन पर सेटअप के लिए README देखें।

## आउटपुट और AI

Original में बोले हुए शब्द देखें। Clean का डिफ़ॉल्ट Hinglish · ABC है। As spoken में मूल लिपि रहती है। AI Rewrite से एक छोटा ड्राफ्ट बनाएँ। Settings → Auto rewrite से हर बार यह चला सकते हैं। English · AI से अनुवाद मिलता है। AI ड्राफ्ट में अर्थ बदल सकता है, इसलिए भेजने से पहले रिव्यू होता है। 2,000 अक्षर तक का इनपुट दें। आउटपुट 320 टोकन पर कट सकता है। ड्राफ्ट छोटा रखें।

Svara.exe के पास SvaraAI फ़ोल्डर रखें। इसमें स्थानीय मॉडल और इंजन हैं। सामान्य Roman Hinglish इनके बिना भी चलता है। English अनुवाद और AI Rewrite के लिए ये फ़ाइलें ज़रूरी हैं।

## YouTube और नेकबैंड

वीडियो के Play या Pause होने से रिकॉर्डिंग शुरू नहीं होती। Use Play / Pause चालू होने पर ऐप को सीधे मिले मीडिया कमांड से रिकॉर्डिंग शुरू होती है। Windows ने बटन ब्राउज़र को दे दिया तो Ctrl + Alt + Space इस्तेमाल करें। ऐप को सीधे मिले बटन से चालू होने पर वह चल रहे ब्राउज़र मीडिया को रोकने की कोशिश करता है।

## सबसे पहले

1. Dictation में **Hindi + English** हिंदी और Hinglish के लिए है। पूरी तरह अंग्रेज़ी बोलते समय **English** चुनें। माइक्रोफ़ोन से 30 सेकंड तक रिकॉर्ड करें या 12 MB तक का छोटा ऑडियो इम्पोर्ट करें।
2. **Hands-free → Try preview** से बिना रिकॉर्डिंग के फ़्लोटिंग विंडो देख सकते हैं। Settings में अपनी पसंद का माइक्रोफ़ोन चुनें। नेकबैंड का बटन और रिकॉर्डिंग इनपुट अलग नियंत्रण हैं।
3. **Use Play / Pause** चालू करने पर Svara Windows के साझा मीडिया बटन का इस्तेमाल करता है। यह कीबोर्ड के Play/Pause पर भी लागू होता है। संगीत के लिए कंट्रोल वापस पाने हेतु इसे बंद करें। कुछ हेडसेट सिर्फ अपने मोबाइल या मीडिया ऐप को संकेत भेजते हैं। Windows में यह हर डिवाइस के साथ काम करने की गारंटी नहीं है।
4. पहले किसी खाली स्थानीय नोट में परीक्षण करें। कर्सर लगाकर Play/Pause एक बार दबाएँ। Listening दिखने के बाद बोलें। दूसरी बार दबाने से रद्द होता है। Esc भी इस्तेमाल कर सकते हैं। बटन दबाकर रखने की जरूरत नहीं।
5. आवाज़ शुरू न होने पर 10 सेकंड में प्रयास रुकता है। सामान्य विराम 3.2 सेकंड है। पहले के लंबे विरामों के अनुसार यह थोड़ा बढ़ता है। Quick और Relaxed भी चुन सकते हैं। अधिकतम अवधि तीन मिनट है। लंबा ऑडियो टुकड़ों में पहचाना जाता है। सीमा पर कटे टेक्स्ट का प्रीव्यू ही दिखता है।
6. **Insert + press Enter** में प्रीव्यू के बाद ऐप मूल फ़ील्ड में टेक्स्ट लिखकर Enter दबाता है। इससे मैसेज तुरंत जा सकता है। सिर्फ़ उस खाली मैसेज फ़ील्ड में इस्तेमाल करें जहाँ भेजना है। Enter का असर लक्ष्य ऐप तय करता है। टर्मिनल, एड्रेस बार और command fields में उपयोग न करें। किसी फ़ील्ड को पहचानना या मैसेज की डिलीवरी सुनिश्चित करना हमेशा संभव नहीं है।
7. **Pause** से ऑटो-सेंड रोकें। फिर **Review** से संपादित करें या **Insert** से सिर्फ लिखें। **Preview only** हमेशा पुष्टि का इंतज़ार करता है। लंबे टेक्स्ट की जाँच के लिए Review बेहतर है। फ़ील्ड की पहचान न हो सके तो प्रीव्यू से ऐप खोलकर कॉपी करें।
8. **Ctrl + Alt + Space** पहली बार रिकॉर्ड करता है, दोबारा दबाने पर रुकता है। इसमें अपने आप Enter नहीं दबता। अधिक अधिकार के साथ चल रहे ऐप और कुछ कस्टम एडिटर टेक्स्ट लेना रोक सकते हैं।
9. मुख्य विंडो का × ऐप को ट्रे में रखता है। पूरी तरह बंद करने के लिए ट्रे आइकन पर राइट क्लिक करके **Quit Svara** चुनें।

## डेटा और सीमाएँ

- डिक्टेशन स्थानीय है। ऐप माइक्रोफ़ोन ऑडियो को फ़ाइल में नहीं लिखता। History डिफ़ॉल्ट में बंद है। चालू करने पर आखिरी 50 मूल ट्रांसक्रिप्ट उसी Windows यूज़र के WebView2 local storage में रहते हैं। History बंद करने से पुराने रिकॉर्ड नहीं मिटते। Clear history अलग से इस्तेमाल करें।
- डिक्शनरी और सेटिंग्स local storage में रखी जाती हैं। डेटा अलग से एन्क्रिप्ट नहीं होता। Copy दबाने पर Windows के क्लिपबोर्ड के नियम लागू हैं। ऐप में रिकॉर्डिंग की अनुमति Windows से मिलनी चाहिए।
- Clean केवल सामान्य सफाई, sentence case, आखिरी विराम और आपकी डिक्शनरी लगाता है। AI Rewrite और अनुवाद अलग विकल्प हैं। नाम, रकम, नकार और बोले गए समय को अवश्य जाँचें। शब्द या मात्रा गलत पहचानी जा सकती है।
- Windows के animation effects बंद करने पर UI reduced-motion सेटिंग का सम्मान करता है। Overlay रिकॉर्डिंग और प्रोसेसिंग की स्थिति दिखाता है। ट्रांसक्रिप्ट बोलना पूरा होने के बाद आता है।

## Developer notes

Build on Windows x64 with Rust MSVC, Visual Studio C++ Build Tools, Windows SDK and WebView2. Run `cargo build --release --locked`. The resulting `target/release/svara.exe` embeds UI, model and DLL. The verified DLL is extracted into %LOCALAPPDATA%\Svara\engine-3.3.3 on first recognition. No Node build stage is required. Run `cargo test --release --locked`. Set SVARA_PCM to an absolute path to a mono 16 kHz little-endian float32 spoken English PCM file for the two audio-fixture tests. The Rust code uses Tauri, CPAL, Windows UI Automation, WebRTC VAD and a serialized Needle C interface. No network service is needed for transcription.

- Model and attribution https://huggingface.co/byteknotlabs/AksharSTT-V4
- Cactus Compute engine, libneedle3.dll from Windows AMD64 3.3.3 wheel https://huggingface.co/Cactus-Compute/needle3/tree/d6c7d6a2e9655505e0f8e23339356dd1705900eb/python
- Model SHA-256 076782372806bc2f6a74299d857fd37b22ec1609ddfbab5a02c2078d5493bd75
- Fonts and icon set from @fontsource-variable/manrope and lucide-static. See assets for notices. Rust dependencies are pinned by Cargo.lock.
- Before public distribution, perform hardware, accessibility, code signing, name availability, third-party licensing and privacy reviews. No public release or signing was performed.

Animation springs use Motion 15.0.3, sampled into Web Animations keyframes. A prebuilt ui/motion.js is included. To change the spring install motion@15.0.3 and esbuild in the development directory and follow the first line in motion-source.js. The demo in Settings uses simulated speech only.


