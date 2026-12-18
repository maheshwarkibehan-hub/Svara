// Latin spellings for conversational Hindi. Overrides keep colloquial words out of the loanword list.
const common=Object.fromEntries((
"मैं:main में:mein हैं:hain है:hai हूँ:hoon हूं:hoon हूँगा:hoonga हो:ho होना:hona होगी:hogi होगा:hoga हुआ:hua हुई:hui हुए:hue होती:hoti होता:hota होते:hote ना:na न:na नहीं:nahi नही:nahi हाँ:haan हां:haan हाँजी:haan अरे:arre तो:to पर:par और:aur ओर:or या:ya कि:ki की:ki को:ko के:ke का:ka से:se इस:is उस:us एक:ek पे:pe ये:ye यह:ye वो:woh वह:woh " +
"मेरा:mera मेरी:meri मेरे:mere मुझे:mujhe मुझको:mujhko हमें:humein हम:hum हमारा:hamara आप:aap आपने:aapne आपकी:aapki आपका:aapka आपके:aapke आपको:aapko आपसे:aapse तुम:tum तुम्हें:tumhe उनको:unko उसे:use मैं:main मैंने:maine मैंने:maine करके:karke उसके:uske इसको:isko उसको:usko इसे:ise इसमें:ismein उसमें:usmein इसका:iska उसका:uska इससे:isse उससे:usse इसकी:iski उसके:uske उसके:uske इसका:iska इसलिए:isliye इसके:iske अंदर:andar तरह:tarah जिस:jis जिनको:jinko जिससे:jisse जैसे:jaise जैसा:jaisa ऐसे:aise वैसे:waise " +
"रहा:raha रही:rahi रहे:rahe गया:gaya गए:gaye गई:gayi जा:ja जाता:jaata जाती:jaati जाते:jaate जाए:jaaye चाहिए:chahiye चाहिये:chahiye चाहते:chahte चाहती:chahti चाहता:chahta सकते:sakte सकता:sakta सके:sake सकती:sakti था:tha थी:thi थे:the थीं:thi होनी:honi दीजिए:dijiye करिए:kariye कीजिए:kijiye कर:kar करते:karte करेंगे:karenge करना:karna करो:karo करता:karta करना:karna करवा:karwa दी:di दे:de दो:do दूंगा:doonga करो:karo देनी:deni देना:dena बंद:band होने:hone जाएगा:jaayega लगेगा:lagega लगाना:lagana लीजिए:lijiye दोबारा:dobara बताइए:batayiye बोल:bol बोलना:bolna बोलते:bolte बोले:bole बोलो:bolo बोलने:bolne बनाना:banana बनाओ:banao बनाएं:banayein भेजना:bhejna भेजो:bhejo भेज:bhej रोक:rok समझ:samajh समझे:samjhe समझना:samajhna दिख:dikh दिखना:dikhna दिखे:dikhe बदल:badal रखना:rakhna रख:rakh लग:lag भेजें:bhejein लगाओ:lagao लिखो:likho लिखना:likhna लिखे:likhe " +
"कौन:kaun कैसे:kaise कब:kab क्यों:kyun क्या:kya वाला:wala वाले:wale वाली:wali अभी:abhi तक:tak जो:jo ही:hi भी:bhi जब:jab तब:tab अब:ab सिर्फ:sirf फिर:phir कोई:koi कुछ:kuch अगर:agar लेकिन:lekin साथ:saath बहुत:bahut इतना:itna ज्यादा:zyada ज़्यादा:zyada चीज:cheez चीज़:cheez चीजें:cheezein चीज़ें:cheezein अच्छा:achha अच्छी:achhi अच्छे:achhe ठीक:theek मतलब:matlab थोड़ा:thoda तो:to बातें:baatein सही:sahi बार:baar बात:baat टाइम:time नाम:naam आज:aaj कल:kal शाम:shaam सुबह:subah बजे:baje दिन:din काम:kaam पहले:pehle बाद:baad मांग:maang माँग:maang मांगें:maangein मांगे:maangein फर्क:farq फ़र्क:farq आवाज:aawaaz आवाज़:aawaaz कृपया:kripya धन्यवाद:dhanyavaad नमस्ते:namaste राहुल:Rahul दिल्ली:Delhi मुंबई:Mumbai महेश:Mahesh पांच:paanch पाँच:paanch पचास:pachaas पंद्रह:pandrah हजार:hazaar रुपये:rupaye मीटिंग:meeting व्हाट्सएप:WhatsApp इंग्लिश:English हिंदी:Hindi हिन्दी:Hindi हिंग्लिश:Hinglish टेक्स्ट:text क्लीन:clean ओरिजिनल:original ऐप:app एप्प:app प्रोजेक्ट:project एप्लीकेशन:application प्ले:play पॉज:pause पॉज़:pause प्रीव्यू:preview यूट्यूब:YouTube पेस्ट:paste ऑटो:auto फिक्स:fix बग:bug बटन:button कोड:code टाइप:type यूजर:user एंड:and स्क्रीन:screen रिप्लाई:reply डिक्टेशन:dictation डायरेक्ट:direct ब्लूटूथ:Bluetooth नेकबैंड:neckband ईयरबड्स:earbuds वॉइस:voice"
).normalize().split(/\s+/).map(x=>x.split(':')))
function phonetic(w){
 const consonants={'क':'k','ख':'kh','ग':'g','घ':'gh','ङ':'ng','च':'ch','छ':'chh','ज':'j','झ':'jh','ञ':'ny','ट':'t','ठ':'th','ड':'d','ढ':'dh','ण':'n','त':'t','थ':'th','द':'d','ध':'dh','न':'n','प':'p','फ':'ph','ब':'b','भ':'bh','म':'m','य':'y','र':'r','ल':'l','व':'v','श':'sh','ष':'sh','स':'s','ह':'h','ळ':'l'}
 const vowels={'अ':'a','आ':'aa','इ':'i','ई':'ee','उ':'u','ऊ':'oo','ऋ':'ri','ए':'e','ऐ':'ai','ओ':'o','औ':'au','ऑ':'o','आ':'aa','ा':'a','ि':'i','ी':'i','ु':'u','ू':'oo','ृ':'ri','े':'e','ै':'ai','ो':'o','ौ':'au','ॉ':'o','ॅ':'e','ं':'n','ँ':'n','ः':'h','ॐ':'om'}
 let out=''
 for(let i=0;i<w.length;i++){
  let c=w[i]
  if(consonants[c]){
   const dotted=w[i+1]==='़'
   out+=dotted?({'फ':'f','ज':'z','ड':'r','ढ':'rh','क':'q','ख':'kh'}[c]||consonants[c]):consonants[c]
   if(dotted)i++
   const n=w[i+1]
   if(consonants[n]||n==='ं'||n==='ँ'||(w.length===1&&c!=='ह'))out+='a'
  }else out+=vowels[c]||''
 }
 return out
}
function roman(s){
 return s.normalize().replace(/[०-९]/g,x=>String(x.charCodeAt(0)-2406)).replace(/[।॥]/g,'.')
 .replace(/[\u0900-\u0963\u0970-\u097f\u200c\u200d]+/gu,w=>{
 const k=w.replace(/[\u200c\u200d]/g,'')
 return common[k]??loan[k]??dakshina[k]??phonetic(k)
 })
}
function dedupe(s){
 let words=s.trim().split(/\s+/),out=[]
 for(let i=0;i<words.length;){
 let skip=0
 for(let n=Math.min(12,Math.floor((words.length-i)/2));n>=1;n--){
 const a=words.slice(i,i+n).join(' ').toLowerCase(),b=words.slice(i+n,i+2*n).join(' ').toLowerCase()
 if(a!==b||/[0-9०-९.!?,:;।]/u.test(a))continue
 if(n===1&&!/^(?:मुझे|मेरा|मैं|हम|कि|आप|को|के|और|वो|इसमें|तो|जो|the|i|please|and|mujhe|main|ki|jo|ismein|woh|aap|hai|इसको|इसका|उसको)$/i.test(a))continue
 if(n>1&&(/^(?:बार बार|धीरे धीरे|baar baar|dheere dheere)$/i.test(a)||/^(?:zero|one|two|three|four|five|six|seven|eight|nine|एक|दो|तीन|चार|पांच|पाँच|छह|सात|आठ|नौ|शून्य)(?: |$)/i.test(a)))continue
 skip=n;break
 }
 if(skip)i+=skip;else out.push(words[i++])
 }
 return out.join(' ')
}
function disfluencies(text){
 return text.split(/\n/).map(line=>dedupe(line
 .replace(/(^|\s)(?:umm+|uhh*|erm+|hmm+|उम्म+|अम्म+|हम्म+|अं+|उह+)[, ]+(?=\S)/giu,'$1')
 .replace(/^(?:(?:हाँ|हां|अच्छा|haan|achha|okay)[, ]+)?(?:तो |to )?(?:मतलब |matlab |basically |you know,? )+(?=\S)/iu,'')
 .replace(/^(?:हाँ|हां|अच्छा|haan|achha)[, ]+(?:तो|to) +(?=\S)/iu,'')
 .replace(/(^|\s)मेरे को(?=\s)/gu,'$1मुझे')
 .replace(/(^|\s)जो कि जो कि /gu,'$1जो कि ')
 .replace(/\s+है ना\s+(?=उस|वो|तो|जो|उसमें|उसको|उससे)/gu,' ')
 .replace(/\s+(?:मतलब|matlab)\s+(?=(?:मैं |मेरे |मुझे |आप |हम |वो |ये |इसमें |उसको |इसको |उसमें ))/giu,' ')
 .replace(/^(?:मुझे|मैं) (?:ये |यह )?(?:चाहता हूँ|चाहता हूं|चाहती हूँ|चाहती हूं) कि आप /u,'आप ')
 .replace(/^(?:i (?:just )?want you to |can you please please )/i,'Please ')
 .replace(/\bto morrow\b/gi,'tomorrow')
 )).join('\n').trim()
}
const casing={api:'API',ui:'UI',ux:'UX',url:'URL',ai:'AI',html:'HTML',css:'CSS',ios:'iOS',youtube:'YouTube',whatsapp:'WhatsApp',github:'GitHub',chatgpt:'ChatGPT',codex:'Codex',svara:'Svara',javascript:'JavaScript',windows:'Windows',bluetooth:'Bluetooth',english:'English',hindi:'Hindi',hinglish:'Hinglish',gmail:'Gmail',pdf:'PDF',llm:'LLM',i:'I'}
function compose(text,latin=true){
 if(!text)return ''
 let s=latin?roman(text):text
 s=s.replace(/\b(?:chat gpt|chatgpt)\b/gi,'ChatGPT').replace(/\b(?:you tube|youtube)\b/gi,'YouTube')
 .replace(/\bwispr flow\b/gi,'Wispr Flow').replace(/\b(?:api|ui|ux|url|ai|html|css|ios|youtube|whatsapp|github|chatgpt|codex|svara|javascript|windows|bluetooth|english|hindi|hinglish|gmail|pdf|llm|i)\b/gi,(w,i,a)=>/[.@/]/.test(a[i-1]||'')||/[.@/][a-z]/i.test(a.slice(i+w.length,i+w.length+2))?w:casing[w.toLowerCase()])
 if(latin)s=s.replace(/\b(ek|do|teen|chaar|char|paanch|panch|chhe|chhah|saat|aath|nau|das|gyarah|baarah|barah) (?=baje\b)/ig,w=>({ek:1,do:2,teen:3,chaar:4,char:4,paanch:5,panch:5,chhe:6,chhah:6,saat:7,aath:8,nau:9,das:10,gyarah:11,baarah:12,barah:12}[w.trim().toLowerCase()]+' '))
 .replace(/\b(?:hai|hain|hoon|tha|thi|the|chahiye|karo|karna|dijiye|dena) (?=(?:aur ek (?:cheez|baat)|ab (?:mujhe|aap|main|hum)|phir (?:aap|mujhe)|doosri (?:baat|cheez)|iske baad |ek aur (?:cheez|baat)|lekin |please |also |isko |isse |uske baad |fir |mujhe |maine |kya aap )\b)/gi,x=>x.trim()+'. ')
 .replace(/\b(ek aur (?:cheez|baat)|pehli baat|doosri baat|iske baad|uske baad) /gi,'$1, ')
 .replace(/^(?:haan toh? |matlab |toh? matlab )/i,'')
 return s.split('\n').map(line=>{
 let x=line.trim().replace(/(^|[.!?]\s+)([a-z])(?=[a-z]*\b)/g,(_,p,c)=>p+c.toUpperCase()).replace(/ +([,.!?])/g,'$1')
 if(!x||/[.!?।…:;,"')\]]$/.test(x)||/\S*(?:https?:|@|www\.|[\\/])\S*$/i.test(x))return x
 let last=x.split(/[.!?]\s+/).pop()
 return x+(/^(?:(?:kya|kaise|kab|kyun|kaun|kahan|how|why|when|where|what|who|can you|could you|would you|do you|is there)\b|क्या |कैसे |क्यों |कब )/i.test(last)||/\b(?:hai kya|karoge kya|kaise karoge|kaise hoga)$/i.test(last)?'?':/[\u0900-\u097f]/.test(x)?'।':'.')
 }).join('\n')
}
