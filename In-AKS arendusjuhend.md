# In-AKS arendusjuhend

**23.04.2026 Versioon 3.3.0**\
**MAA- JA RUUMIAMET 2026**

## Sisukord

1. Tutvustus ................................................................................................................................................................ 5
2. Nõuded .................................................................................................................................................................... 6
3. Koodi genereerimine ......................................................................................................................................... 7
   3.1. Erinevad komponendi režiimid ......................................................................................................................... 7
   3.2. Objektide liigid ja prioriteedid ........................................................................................................................... 8
   3.3. Kaardikihid ........................................................................................................................................................... 16
      3.3.1. Aluskaartide valik ................................................................................................................................................ 16
      3.3.2. Kaardikihtide valik .............................................................................................................................................. 16
      3.3.3. Täiendavad WMS kihid ..................................................................................................................................... 17
   3.4. EHAK filter .............................................................................................................................................................. 17
   3.5. Asukoha märkimine kaardile .......................................................................................................................... 17
   3.6. Genereeritud In-AKS komponendi kood ...................................................................................................... 18
4. In-AKS komponent .......................................................................................................................................... 20
   4.1. Kaart ........................................................................................................................................................................ 20
   4.2. Aadresside otsimine .............................................................................................................................................. 21
      4.2.1. Korteri otsing ........................................................................................................................................................... 22
      4.2.2. Ajaloolised aadressid ............................................................................................................................................. 23
      4.2.3. Filtrid .......................................................................................................................................................................... 23
5. In-AKS API ........................................................................................................................................................... 24
   5.1. Funktsioonid ............................................................................................................................................................ 24
      5.1.1. hideResult() ................................................................................................................................................................. 24
      5.1.2. setAddress(address, search) ................................................................................................................................. 24
      5.1.3. showMap() .................................................................................................................................................................. 25
      5.1.4. hideMap() .................................................................................................................................................................... 25
      5.1.5. searchAddress(ads_oid, bbox, kort_ads_oid) .................................................................................................. 26
      5.1.6. searchByBbox(text, bbox) ...................................................................................................................................... 26
      5.1.7. searchByGeometry(text, geometry) .................................................................................................................... 27
      5.1.8. setInfo(turnOn) .......................................................................................................................................................... 28
      5.1.9. toggleFullscreen(turnOn) ...................................................................................................................................... 28
      5.1.10. pointAddressXY(x, y) ............................................................................................................................................. 29
      5.1.11. pointAddressLonLat(lon, lat) ............................................................................................................................ 29
      5.1.12. saveMap() ................................................................................................................................................................. 30
      5.1.13. printMap() ............................................................................................................................................................... 30
      5.1.14. updateSize() ............................................................................................................................................................ 30
   5.2. Sündmused ............................................................................................................................................................... 30
      5.2.1. mapPictureReady ..................................................................................................................................................... 30
      5.2.2. mapNavigate .............................................................................................................................................................. 31
      5.2.3. inaadressLoaded ....................................................................................................................................................... 31
      5.2.4. addressSelected ......................................................................................................................................................... 32
      5.2.5. noResultXY ................................................................................................................................................................... 32
   5.3. Sündmuste namespace tugi .............................................................................................................................. 32
   5.4. Sisendi kirjeldus ...................................................................................................................................................... 33
   5.5. Väljundi kirjeldus ................................................................................................................................................... 40
      5.5.1. Objektipõhise otsingu väljund ........................................................................................................................... 41
      5.5.2. Aadressipõhise otsingu väljund ....................................................................................................................... 45
      5.5.3. Väliste andmeallikate tulemuste väljund ...................................................................................................... 50
6. In-AKS redaktor API ....................................................................................................................................... 52
   6.1. Joonistamine ja redigeerimine ......................................................................................................................... 52
   6.2. Olemasoleva kuju taas kuvamine kaardile ................................................................................................. 53
   6.3. Kujundus .................................................................................................................................................................... 54
   6.4. Sisendi kirjeldus ...................................................................................................................................................... 55
   6.5. Funktsioonid ............................................................................................................................................................ 59
      6.5.1. setGeomObject(geomObject, fit) ......................................................................................................................... 59
      6.5.2. setVectorObjects(features, style, fit) .................................................................................................................. 59
      6.5.3. getInADS() ................................................................................................................................................................... 60
   6.6. Sündmused ............................................................................................................................................................... 60
      6.6.1. featureAdded .............................................................................................................................................................. 60
      6.6.2. featureModified ......................................................................................................................................................... 61
      6.6.3. featureDeleted ........................................................................................................................................................... 61
      6.6.4. featureSelected .......................................................................................................................................................... 62
7. Gazetteer-teenuse kirjeldus ........................................................................................................................ 63
   7.1. Sisendi kirjeldus ...................................................................................................................................................... 63
   7.2. Väljundi kirjeldus ................................................................................................................................................... 66
      7.2.1. Aadressi järgi pärides .......................................................................................................................................... 66
      7.2.2. ADR_ID järgi pärides ............................................................................................................................................ 69
      7.2.3. In-AKS_OID järgi pärides .................................................................................................................................... 74
      7.2.4. ADOB_ID järgi pärides ........................................................................................................................................... 80
      7.2.5. HOONEOID järgi pärides .................................................................................................................................... 81
      7.2.6. Päritoluregistri tunnuse järgi pärides .......................................................................................................... 84
      7.2.7. Katastritunnuse järgi pärides ............................................................................................................................. 87
      7.2.8. Koordinaatide järgi pärides .............................................................................................................................. 89
      7.2.9. Korteri järgi pärides ............................................................................................................................................... 97
      7.2.10. Filtritega päring ................................................................................................................................................... 101
      7.2.11. Seostega päring .................................................................................................................................................... 111
      7.2.12. EHR ja KR seostega päring ............................................................................................................................ 118
      7.2.13. EHR ja AR seostega päring ............................................................................................................................ 120
      7.2.14. KNR ja POI päring ............................................................................................................................................... 123
      7.2.15. Väljundi parameetrite kirjeldus ................................................................................................................... 128
      7.2.16. Kvaliteedi võimalikud väärtused ................................................................................................................. 132
      7.2.17. Vigade haldus ...................................................................................................................................................... 135

---

## 1. Tutvustus

Tegemist on aadressiandmete süsteemi andmeid sisaldava integreeritava aadressiotsingu kasutajaliidesega (In-AKS), mida on võimalik lihtsalt paigutada erinevatesse veebipõhistesse infosüsteemidesse. Komponenti võib kasutada lihtsalt klassikalise aadressiotsinguna või süsteemide poolt, kus on vaja leida otsitavale aadressile normaliseeritud ja In-AKS-i nõuetele vastav vastete loend koos objekti infoga.

Käesolev juhend on suunatud arendajale, kes kasutab koodi genereerimiseks vastavat kasutajaliidest <https://aks.geoportaal.ee/inaks/generaator> ning samas integreerib seda ka komponenti kasutavasse infosüsteemi. Eespool soovitatud aadressil oleva koodigeneraatori väljund sobib väga hästi otse kasutamiseks näiteks kodulehele aadressiotsingu lisamiseks.

Kasutajaliidese avalehelt leiab In-AKS näidiskomponendi, mida kasutaja saab visuaalselt näha ja proovida. Samuti on link kasutusjuhendile ja arendusjuhendile. Esimene on suunatud kõikidele, nii tavakasutajatele, kes tahavad genereeritud koodi otse kasutada kui ka arendajatele kes soovivad In-AKS kasutada näiteks teises infosüsteemis.

In-AKS komponendiga suhtlemine käib üle JavaScript liidese. Erinevate tegevuste peale nagu näiteks aadressi valik, saadetakse komponendi poolt In-AKS komponenti kasutavale süsteemile JavaScript objekt aadressiandmetega, kasutades väljapoole saadetavat sündmust ehk nn DOM-event’i. Samuti on võimalus välisel süsteemil kutsuda välja In-AKS erinevaid funktsioone.

## 2. Nõuded

Brauseritest on toetatud kõige uuemad operatsioonisüsteemide poolt toetatud brauseri versioonid.

- **Windows:** Mozilla Firefox, Google Chrome, Microsoft Edge (Chromium)
- **MacOS:** Mozilla Firefox, Google Chrome, Safari
- **Linux:** Mozilla Firefox, Google Chrome

Kaardiga komponendi minimaalseks mõõtudeks on soovitatavalt 300x300px.

## 3. Koodi genereerimine

Koodi genereerimine on jaotatud eraldi lehekülgedeks, kus kasutaja saab teha valikuid, milliste sätetega komponent luuakse.

### 3.1. Erinevad komponendi režiimid

Esmalt tuleb valida, millisel kujul In-AKS komponenti soovitakse. Erinevad variandid:

| Režiim | Kirjeldus |
| --- | --- |
| Aadressiotsing kaardiga | Kuvatud on nii aadressiotsingu kast kui kaart, kus leitud aadresse kuvatakse. Samuti on võimalik aadressi valikut sooritada kaardil. |
| Aadressiotsing kaardiga (vaikimisi kaart suletud) | Analoogne esimese variandiga, kuid vaikimisi on kaart suletud. Kaardiga kuvamiseks või uuesti peitmiseks on eraldi nupp. |
| Aadressiotsing ilma kaardita | Kuvatud on ainult aadressiotsingu kast. Antud režiimis on võimalik kasutada ainult aadressipõhist otsingut. |
| Ainult kaart asukoha kuvamiseks | Kuvatud on ainult kaart, ning kasutajaliidese kaudu aadresse otsida ei ole võimalik. Antud režiim on mõeldud konkreetsete aadresside kuvamiseks, andes In-AKS komponendi loomisel ette kuvatavad aadressid. Kaardi peal saab kasutaja soovi korral kuvatud aadresside hulgast valiku teha. |

Lisaks tuleb sisestada DIV elemendi ID väärtus, mille sisse In-AKS komponent paigutatakse. Antud lehel on ka võimalus valida, kas kaardile kuvatakse mõõtkava, kas soovitakse komponendis võimalust valida keelt ning kas kaardil on mõõtmise tööriist. Kui on soov In-AKS komponenti kasutada täisekraanvaates (näiteks mobiilse vaate jaoks), siis tuleks märkida ka linnuke „Kasutan komponenti täisekraanvaates“.

Otsinguriba kohandamiseks on võimalus teha valik, kas tulemusnimekirjas saab navigeerida noolte ja enter klahviga, valida otsinguriba vaikimisi aktiveeritud olekut, peale valiku tegemist tulemuste loendi sulgemist ning otsingu lahtri valitud aadressiga täitmist. Samuti saab valida otsinguriba paiknemist kaardi suhtes kas kaardi all või üleval.

### 3.2. Objektide liigid ja prioriteedid

Raadionupp võimaldab valida kas otsing tehakse aadressipõhiselt või konkreetsete objekti liikide hulgast (objektipõhine otsing).

Objektide liigid:

- **Üldine aadressipõhine otsing** – otsitakse kõikide objekti liikide hulgast ning tulemuses on kuvatud leitud aadressid (kui sama aadressiga on seotud mitu objekti, siis kuvatakse prioriteetsuse reeglite alusel prioriteetseim).
- **Vali objekti liigid (objektipõhine otsing)** – saab valida objekti liigid, mille hulgast otsitakse. Otsingu tulemusse kuvatakse kõik leitud objektid, millele otsitav aadress vastab, objektid on järjestatud prioriteetsusreeglite alusel. Kui objekti liikidest on valitud ka hoone, siis on võimalus otsingut kitsendada selliselt, et otsitakse ainult UN tunnusega (unikaalaadressi nõudega) hooneid. Unikaalaadressi nõudvad hooned on näiteks elamud, koolid, ärihooned, majutushooned, haiglad jmt. Unikaalaadressi mitte nõudvad hooned on nt kuurid jt kõrvalhooned, kus ei eeldata inimeste igapäevast viibimist.
  Lisaks on võimalus hoonete otsingu puhul kaasata otsingusse ka korterid. Korteri valiku puhul on võimalus lasta kasutajatel sisestada ka uusi kortereid (korteri numbrit), kuid need ei salvestu In-AKS süsteemi ning on ainult informatiivsed välisele süsteemile. See funktsionaalsus on In-AKS-is seetõttu, et läbi In-AKS kasutajaliidese saaks sisestada korterinumbri, mis saadetakse sündmuse koosseisus edasi välisele süsteemile.
  *NB! Maa- ja Ruumiamet palub In-AKS-ist puuduvate korterite (nn uute korterite), tegelikkusega vastuolus olevate või muude probleemsete andmete kohta saata info aadressile [ads.abi@maaruum.ee](mailto:ads.abi@maaruum.ee).*
- **Välised andmeallikad:** Kui süsteemis on konfigureeritud väliseid andmeallikaid, saab neid koodigeneraatoris otsingusse kaasata eraldi lehel. Igal välisel andmeallikal võib olla üks või mitu objekti tüüpi, mida saab eraldi sisse/välja lülitada. Väliste andmeallikate tulemused kuvatakse otsingutulemuste loendis eraldi grupina koos tavaliste In-AKS aadressidega.

Võimalus on määrata, kas ja millised POI ja KNR objektid osalevad otsingus. Märkides vastavad märkeruudud, on võimalik filtreerida otsingu tulemusi POI ja KNR tüübigrupi alusel. Otsingut on võimalik kitsendada ka selliselt, et otsitakse ainult asumeid, kvartaleid, väikesaari ja osavaldasid.

Juhul kui valitud on objektipõhine otsing, siis on võimalik valida, kas kuvada ka kasutajale täiendavad filtrid. Juhul kui märkeruut „kuva filtrid“ on märgitud, kuvatakse kasutajale otsingukasti kõrvale nupp, millest saab avada filtrite ploki, kus kasutaja saab määrata, millistest liikidest otsitakse (kuvatud on ainult koodigeneraatoris märgitud objekti liigid). Samuti saab otsingut piirata EHAK filtriga või joonistada kaardile ringi, mis alast objekte otsitakse. Filtrid on rakendatud ka siis, kui filtrite plokk on suletud.

Lisaks saab kasutaja märkeruutude märkimisega teha järgnevaid valikuid:

- valiku „võimalusel peab valima hoone“ puhul näidatakse vastuste nimekirjas olevale katastriüksusele klõpsates katastriüksusel olevaid hooneid. Kui kasutaja valib välja katastriüksuse, millel paiknevad hooned, siis kuvatakse kasutajale valik kõigi antud katastriüksusel paiknevate hoonetega ja ta peab neist ühe välja valima, enne seda aadressiobjekti väljavalimise võimalust sündmust ei teki.
- Märkides valiku „kuva mitte-UN hooned ja katastriüksused eristuvalt“, kuvatakse vastuses mitte-UN hooned ja katastriüksused eristuvat tooni ehk hallilt.
- Valiku „kasuta assistente“ puhul saab kasutaja valida, kas otsingutulemuste leidmiseks kasutatakse assistente (nt ajaloolised aadressid, asuminimetused, huviobjektide nimetused). Kui assistentide kasutamine on välja lülitatud, tehakse otsing ainult kehtivatest koha-aadressidest (kõik otsingusõnad peavad koha-aadressis esinema). Tn-tänav jne levinumad sünonüümide asendused tehakse ka sellisel juhul.
- Valik „kaasa otsingutulemustesse ka ootel olekuga katastriüksused“ tähendab, et kaasatakse vastustesse ka katastriüksused, mis on In-AKS-is registreeritud, aga katastris veel lõpuni kantud ei ole (katastritunnus võib neil juba olemas olla). Antud valikuga saab ka selliseid katastris veel lõpuni registreerimata katastriüksuseid In-AKS-is otsida (reeglina nende vastuste hulka kaasamine ei ole asjakohane).
- Märkides valiku „tehakse diakriitikute (nn täpitähtede) asendused“, pakutakse näiteks otsingukasti sisestuse „Viru väljak“ puhul Viru väljaku vasteid.
- Valiku „kuva tehnilised aadressid“ puhul kaasatakse vastusesse ka tehnilised aadressid. Tehnilised aadressid on sellised hoonestamata katastriüksuste aadressid, kus esineb number või tehniline liigisõna. Ennekõike on tegemist teid, trasse ja muid analoogilisi tehnilisi objekte teenindavate hoonestamata katastriüksustega. Sellistel aadressidel ei saa inimesed elada või ettevõtted tegutseda, seega kui on vaja selliste elu- või tegutsemiskohtade aadresse leida, siis oleks otstarbekas jätta tehnilised aadressid vastustesse kaasamata, et ekslikult ei valitaks ebasobivaid aadresse. Samas kui aadressiotsingu eesmärk ongi leida tehnilise iseloomuga aadresse (nt põllumaatükke vms), siis tuleb ka tehnilised aadressid otsingutulemustesse kaasa.
- Valiku „filtreeri otsinguid kasutaja asukoha järgi (geolokatsiooni põhjal)“ on võimalik piirata otsingutulemusi kasutaja asukohast sõltuvalt ning lisaks valida Otsingu raadius (meetrites), mis ala seest otsingut teostatakse.

Prioriteetsuse reeglid näitavad ära, millist objekti eelistatakse aadressipõhise otsingu puhul või millise järjestuse alusel objektid järjestatakse kui on valitud objektipõhine otsing. Samal lehel on võimalik valida, kas otsitakse ka ajalooliste aadresside hulgast või mitte. Kui on soov otsida ka ajalooliste aadresside hulgast, saab lisaks määrata, mis aastast alates ajaloost aadresse otsitakse.

### 3.3. Kaardikihid

#### 3.3.1. Aluskaartide valik

Kui valitud on režiim, mis sisaldab ka kaarti, siis saab valida, millised aluskaardi valikud on komponendile lisatud. Juhul kui valitakse rohkem kui üks kiht, siis saab ka määrata, milline on vaikimisi valitud aluskaart.

#### 3.3.2. Kaardikihtide valik

Lisaks aluskaardile saab lisada kaardile ka aluskaardile kuvatavaid teisi kihte, nt. aadressid või katastriüksused (need kaardikihid on alati kuvatud kaardile ning kasutajal ei ole võimalik neid välja/sisse lülitada).

#### 3.3.3. Täiendavad WMS kihid

Kaardile on võimalus lisaks aluskaardile ja Maa- ja Ruumiameti kaartidele kuvada ka täiendavaid kolmandate osapoolte WMS kaardi kihte. Selleks tuleb lisada WMS url, kus on lisatud ka versiooni number ja kihtide loetelu. Näiteks: `http://kaart.maaamet.ee/wms/aadressid?version=1.1.1&layers=ads_hoone,ads_hoone_aadr`. WMS urle on võimalus lisada mitu. Valitud kihid lisatakse kaardile kõige peale sellises järjekorras nagu nad koodigeneraatoris lisati ning juhtida neid kihte kaardilt ei saa.

### 3.4. EHAK filter

Võimalik on otsingu tulemust piirata EHAK filtriga valides maakonna, omavalitsuse või asustusüksuse. Sellisel juhul otsitakse objekte ainult valitud EHAK piirkonnast ning kaart avatakse vaikimisi valitud EHAK alas.

### 3.5. Asukoha märkimine kaardile

Kui avalehelt minna „Asukohtade kuvamiseks kaardi genereerimine“ lehele või valida komponendi režiimiks „Ainult kaart asukoha kuvamiseks“, siis on sellel lehel võimalik märkida kaardile kuvatavaid punkte koos märgenditega. Punkti valimiseks tuleb sisestada aadressi otsingusse otsitav aadress ja teha loendist valik või klikkida kaardil sobivas kohas. Valiku tegemisel kuvatakse kaardi kõrvale tekstilahter leitud aadressiga ja kaardile marker koos märgendiga. Märgendi teksti on võimalik muuta, sisestades lahtrisse sobiva nime (maksimum sümbolite arv on 120). Märgendi asemel on võimalik kuvada teksti ka kohtspikrisse või neisse mõlemaisse. Viimasel puhul soovides märgendisse ja kohtspikrisse kuvada erinevat teksti, tuleb teksti lisada püstkriips (`|`). Siis kuvatakse püstkriipsule eelnev tekst märgendisse ja järgnev tekst kohtspikrisse. Punkte on võimalik kaardile lisada mitu, korrates eelpool nimetatud tegevusi. Punkte on võimalik kustutada vajutades tekstilahtri kõrval oleval nupul „kustuta“ või loendi lõpus oleval nupul „kustuta objektid“. „Mahuta“ nupp mahutab kaardil kõik valitud punktid.

*Pildil märgend – märgitud punkti juurde kuvatav tekst.*\
*Pildil kohtspikker – märgitud punktile kursoriga minnes kuvatav tekst.*

Valitud kaardi asukoht on ühtlasi ka avavaateks genereeritud in-In-AKS komponendil. Avavaate muutmiseks tuleb sellel lehel soovitud kohta navigeerida.

### 3.6. Genereeritud In-AKS komponendi kood

Viimasel lehel esitatakse kood, mis genereeriti eelnevate valikute põhjal. Välja on toodud kood, mis on vaja lisada HTML lehe päisesse (In-AKS komponendi JavaScript). Ning JavaScripti kood, mis on vajalik In-AKS komponendi käivitamiseks. Välja on toodud ka HTML lehe näidis, kus on kasutatud genereeritud koodi. Koodi saab kopeerida, vajutades akna paremas servas olevale kopeerimise ikoonile.

Komponendi laius ja kaardiga komponendi puhul ka kõrgus on võimalik paika panna div elemendi kõrguse ja laiusega. Vaikimisi on komponendi laius 100% ja kaardiga komponendi puhul kõrgus 450px. Vaikimisi on komponent samas keeles, milles oli koodigeneraator. Kuid koodis on võimalik `lang` parameetri väärtust muuta vastavalt siis kas eesti keel (`et`), inglise keel (`en`) või vene keel (`ru`).

Kui komponenti kasutatakse koos kaardiga, siis juhul kui komponent või kaart selles on vaikimisi peidetud (`style="display:none"`), siis tuleb peale selle nähtavaks tegemist kutsuda välja funktsioon `updateSize`, mis värskendab kaarti. Sama funktsiooni tuleb ka siis välja kutsuda, kui programselt muudetakse in-ads konteineri suurust.

Juhul kui In-AKS komponenti kasutav süsteem asub HTTPS aadressil, siis on võimalik In-AKS ka üle HTTPS-i kasutada (<https://aks.geoportaal.ee/inaks/inaadress>). Kuna In-AKS komponent teeb aadresside pärimiseks get päringuid gazetteer teenuse poole, siis juhul kui leht, milles komponent paikneb, kasutab Content-Security-Policy headerit, tuleb ka lubada päringud `inaadress.maaamet.ee` aadressile.

Juhul kui on soov kasutada In-AKS komponenti oma kujundusega, siis tuleb komponendi stiilid oma lehel lihtsalt üle kirjutada.

---

## 4. In-AKS komponent

### 4.1. Kaart

Sõltuvalt konfiguratsioonist koosneb komponent kas kaardist koos otsingu väljaga, ainult kaardist, ainult otsingu väljast või otsingu väljast ja nupust, millega on võimalik kaart nähtavale tuua.

Kaart koosneb kaardipildist, ning kaardile kuvatud kaardikihid ei ole kasutaja poolt juhitavad. Kaardil kuvatavad komponendid on:

1. Aluskaardi valiku loend (oleneb seadistustest, millised aluskaardid on lisatud).
2. Navigeerimise nupud, millega on võimalik kaarti suurendada ja vähendada. Suurendamine ja vähendamine toimub ka arvutihiire rullikut kasutades.
3. Infopäringu nupp. Lülitades sisse infopäringu nupu ja klikkides kaardil mõnel objektil on kasutajal võimalik näha täpsemat infot valitud objekti kohta.

Infopäring kuvab andmed olenevalt, milline valik tehti objekti liikide määramisel. Kui valiti üldine aadressiotsing, siis kuvatakse loend kõikidest objektidest, mis antud kohas leiti. Kui seadistamisel valiti kindlad objekti liigid, siis kuvatakse objekte ainult nendest liikidest. Akent on võimalik sulgeda ka kasutades klahvi Esc.

Kaardil klikkides on võimalik teha aadressi valik (kui tegemist on režiimiga, kus kaart on kuvatud). Selleks tuleb navigeerida sobivasse kohta ja klikkida otsitaval objektil. Kui valitud kohas eksisteerib ainult 1 objekt, siis kuvatakse aadressiotsingu kasti selle objekti aadress ja oranž marker kuvatakse kohta, kuhu klikiti. Kui valitud kohas paikneb mitu samaliigilist objekti, siis küsitakse kasutaja käest, millist objekti soovitakse valida. Sooritades valiku ja kinnitades selle, kuvatakse aadressiotsingu kasti valitud objekti aadress.

Kaardil objekte valides pakutakse mõõtkava vahemikus 4000-40000 valikusse katastriüksuseid, EHAK, väikekoht ja liikluspind objekte. Allpool mõõtkava 4000 kuvatakse valikusse lisaks ka hooneid. Kui konfigureeritud on vaid kindlat liiki objektid, pakutakse kasutajale vaid neid.

### 4.2. Aadresside otsimine

Aadressiotsingu lahtrisse aadressi sisestades, pakutakse jooksvalt valikuid leitud aadressidest. Otsida saab ka sisestades huvipunkti nime (näiteks „Linnahall“) või postiindeksi ja vähemalt 2 tähte (näiteks „10621 Mustamäe tee 51“). Samuti saab otsida mitteametliku piirkonna ehk mitteametliku linnaosa või asumi alusel (näiteks „Koidu 26 Kassisaba“). Kui otsitakse ainult aadresse (ilma POI ja KNR salvedeta), siis tulemuste loend sisaldab alati maksimaalselt 10 aadressi, kui leitud aadresside hulgas otsitavat aadressi ei ole, tuleb otsitavat aadressi täpsustada.

Kui leitud aadresse on 5 või vähem, siis kuvatakse ja mahutatakse leitud aadressid koheselt ka kaardile (kui komponent töötab kaardiga režiimis). Sel juhul on iga aadressi ees oranž marker, mis näitab ära, kus antud aadress kaardil paikneb. Kui otsing seadistati töötama objektipõhiselt (valiti konkreetsed objektide liigid, millest otsitakse), siis on otsingu tulemuses ära toodud ka see, mis liiki objektiga on tegemist (KÜ – katastriüksus, HÜ – EHAK, LP – liikluspind, VK – väikekoht, H – hoone). Kui otsitakse lisaks ka POI või KNR salvedest, siis igast salvest tagastatakse maksimaalselt 5 objekti ning endiselt kui kõigi salvede tulemuste koguarv on 5 või väiksem, siis kuvatakse ja mahutatakse tulemus ka kohe kaardile.

Lisaks hiire kasutamisele on kuvatud aadresside nimekirjas võimalik liikuda üles-alla ka klahvide tab ja shift+tab abil ning valikut kinnitada klahviga Enter. Kui kasutaja ei tea aadressi või ei leia seda mingil põhjusel, siis on võimalik aadressi valik teha alati ka kaardil (kui tegemist on režiimiga, kus kaart on kuvatud). Selleks tuleb navigeerida sobivasse kohta ja klikkida otsitaval objektil.

#### 4.2.1. Korteri otsing

Kui seadetes on lubatud ka korterite otsing, siis neid on võimalik otsida kahte moodi. Kui sisestada aadress koos korteriga (eraldajaks sidekriips), näiteks Sõle 5-40, siis pakutakse tulemustesse kohe aadresse koos korteriga. Kui aga sisestada ainult hoone aadress, siis peale aadresside loendist valiku tegemist kuvatakse eraldi loend koos korteri numbritega, kust kasutaja saab valida sobiva korteri. Loendis on võimalik liikuda ka klahvide üles-alla abil ja kinnitada valikut klahviga Enter.

Kui In-AKS komponendi seadetes on lubatud ka uute korterite lisamine, siis on loendisse kuvatud ka valik „muu“, mille valides avaneb eraldi dialoog, kuhu kasutaja saab sisestada korteri numbri. Korterid, mis on mitteeluruumid on eraldi tähistatud (MR). Samuti võib korteri numbri, mida ei eksisteeri In-AKS süsteemis sisestada aadressiotsingu reale koos aadressiga.

#### 4.2.2. Ajaloolised aadressid

Kui kasutaja otsib ajaloolise aadressi järgi (nt. Lomonossovi 21), siis otsingu tulemuses on kuvatud siiski kehtivad aadressid, kuid sulgudes on ära toodud ajalooline aadressi osa trükitähtedega (nt. (M. LOMONOSSOVI TÄNAV 21) Gonsiori tn 21, Kesklinna linnaosa, Tallinn, Harju maakond).

#### 4.2.3. Filtrid

Kui tegemist on objektipõhise otsinguga, siis on võimalus kuvada In-AKS komponendis ka täiendavad filtrid. Seal saab määrata, millistest objekti liikidest otsitakse (kuvatud on ainult need liigid, mis on komponendi seadetes lubatud). Samuti on võimalus otsingu tulemust piirata EHAK filtriga, sisestades EHAK otsingu lahtrisse nime ja valides loendist vastava EHAK objekti. Lisaks on võimalus joonistada kaardile ruumifiltrina kas ring või ristkülik (piirikast) — sel juhul otsitakse objekte vaid joonistatud alast. Mõlemad ruumifiltri tüübid on üksteist välistavad; ühe aktiveerimine deaktiveerib teise. Joonistatud ala ja EHAK filtri saab tühistada vajutades filtrite kõrval olevat puhasta nuppu. Joonise saab kustutada ka vajutades uuesti joonista nuppu. Kui välised andmeallikad on konfigureeritud, kuvatakse filtripaneelis ka väliste andmeallikate objekti tüübid, mida saab eraldi sisse/välja lülitada. Filtrid on rakendatud ka siis kui filtrite plokk on suletud.

---

## 5. In-AKS API

In-AKS komponendiga suhtlemine käib üle JavaScript liidese. Erinevate tegevuste peale nagu näiteks aadressi valik, saadetakse komponendi poolt In-AKS komponenti kasutavale süsteemile (edaspidi: välisele süsteemile) JavaScript objekt aadressiandmetega, kasutades DOM-event’i. Samuti on võimalus välisel süsteemil kutsuda välja In-AKS erinevaid funktsioone.

### 5.1. Funktsioonid

In-AKS komponent sisaldab järgmisi funktsioone:

#### 5.1.1. hideResult()

Kuna peale leitud aadresside loendist valiku tegemist aadresside loendit ei tühjendata ega ka peideta, siis on võimalus välisel süsteemil soovi korral seda teha, kutsudes välja funktsiooni `hideResult()`.

```javascript
var inAadress = new InAadress({"mode":1,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
document.addEventListener('addressSelected', function(e){
    inAadress.hideResult(); 
});
```

*Antud funktsioon on kasutatav vaid aadressiotsingu sisestusväljaga versioonis (sisendparameetri „mode“ väärtus 1, 2 või 3).*

#### 5.1.2. setAddress(address, search)

- `address`: String – aadressitekst, mida kuvada otsingulahtrisse
- `search`: Boolean – kas teostada antud aadresstekstiga kohe ka otsing

Samuti on võimalus peale kasutajapoolt valiku tegemist väärtustada aadressiotsingu kast valitud aadressiga,⁢ kasutades selleks meetodit `setAddress(address, search)`. Juhul kui `search` parameeter puudub või väärtus on false,︌ siis antud meetod ei tee aadressiotsingut vaid ainult väärtustab aadressiotsingu kasti.⁢ Search parameetri väärtuse true korral,⁪ teostatakse kohe ka aadressiotsing.︅

```javascript
var inAadress = new InAadress({"mode":1,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART", "searchLayers":["KATASTRIYKSUS"]});
inAadress.setAddress("Mustamäe tee 51", true);
```

#### 5.1.3. showMap()

Kui komponent töötab režiimis, kus kaart on vaikimisi peidetud („mode“ väärtus 2), siis on võimalik programselt kaarti nähtavale tuua.⁢

```javascript
var inAadress = new InAadress({"mode":2,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
document.addEventListener('addressSelected', function(e){
    inAadress.showMap(); 
});
```

#### 5.1.4. hideMap()

Kui komponent töötab režiimis, kus kaart on vaikimisi peidetud („mode“ väärtus 2), siis on võimalik programselt kaarti peita.⁬

```javascript
var inAadress = new InAadress({"mode":2,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
document.addEventListener('addressSelected', function(e){
    inAadress.hideMap(); 
});
```

#### 5.1.5. searchAddress(ads_oid, bbox, kort_ads_oid)

- `ads_oid`: Array – aadressiobjekti identifikaatori (versiooniülene) väärtuste loend, mida otsida ja kaardil kuvada.​
- `bbox`: String – koordinaadid, mille sisse tulemus mahutatakse kujul „minx,miny,maxx,maxy“ või samuti võib väärtuseks olla number (bbox-i kordaja).
- `kort_ads_oid`: String – kui sisendiks on üks hoone ads_oid, siis on võimalik kaasa anda ka korteri ads_oid väärtus.

```javascript
var inAadress = new InAadress({"mode":4,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
document.addEventListener('inaadressLoaded', function(e){
    inAadress.searchAddress(["EE01708680","ME02768850"]); 
});
```

#### 5.1.6. searchByBbox(text, bbox)

- `text`: String — otsitav aadressitekst (minimaalselt 3 tähemärki)
- `bbox`: String — piirikast L-EST97 koordinaatides, formaat "minx,miny,maxx,maxy"

Pärib gazetteer teenusest antud tekstile vastavad aadressid,︂ mis jäävad etteantud piirikasti sisse.⁮ Kõik komponendi seaded (otsitavad objekti liigid,︋ filtrid, keel jne) rakendatakse automaatselt. Tulemused kuvatakse komponendi otsingutulemuste paneelis.‬ Tagastab Promise, mis laheneb vastuse objektiks,︇ mis sisaldab `addresses`, `pois`, `knrs` ja `externalResults` massiive.

```javascript
var inAadress = new InAadress({
    "mode": 1, "container":"inAadress", "baseLayers":["ALUSKAART"], "defaultBaseLayer":"ALUSKAART" 
});
document.addEventListener('inaadressLoaded', function(e){ 
    inAadress.searchByBbox("Tamme","540000,6585000,545000,6590000")
    .then(function(result){
        console.log(result.addresses); 
    }); 
});
```

#### 5.1.7. searchByGeometry(text, geometry)

- `text`: String — otsitav aadressitekst (minimaalselt 3 tähemärki). Valikuline — funktsiooni saab kutsuda ka ainult geomeetriaga.︄
- `geometry`: GeoJSON geomeetria objekt — peab sisaldama väljasid `type` ja `coordinates`. Koordinaadid peavad olema WGS84 (EPSG:4326) formaadis. Toetatud geomeetria tüübid: Point, LineString, Polygon.

```javascript
var inAadress = new InAadress({
    "mode": 1, "container":"inAadress", "baseLayers":["ALUSKAART"], "defaultBaseLayer":"ALUSKAART" 
});
document.addEventListener('inaadressLoaded', function(e){ 
    var geometry = {
        "type":"Polygon",
        "coordinates":[[
            [24.70, 59.43], [24.75, 59.43], [24.75, 59.45], [24.70, 59.45], [24.70, 59.43] 
        ]]
    };
    inAadress.searchByGeometry("Tamme", geometry) 
    .then(function(result){
        console.log(result.addresses); 
    }); 
});
```

#### 5.1.8. setInfo(turnOn)

Kui komponent töötab režiimis, kus on olemas ka kaart („mode“ väärtus 1, 2 või 4), siis on võimalik programselt infopäringu režiimi sisse/välja lülitada.

```javascript
var inAadress = new InAadress({"mode":1,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
inAadress.setInfo(true);
```

#### 5.1.9. toggleFullscreen(turnOn)

Võimalus lülitada In-AKS komponent täisakna režiimile või sellest väljuda. Täisakna režiim on kasutatav vaid kaardiga otsingus ja ainult kaardi vaates (mode=1 või mode=4).

```javascript
var inAadress = new InAadress({"mode":1,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
inAadress.toggleFullscreen(true);
```

#### 5.1.10. pointAddressXY(x, y)

Võimalus koordinaatide järgi pärida aadresse. Andes ette L-EST x (7-kohaline) ja y (6-kohaline) koordinaadi, tehakse päring ja kuvatakse kaardile antud kohast leitud aadress.⁭

```javascript
var inAadress = new InAadress({"mode":1,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
document.addEventListener('inaadressLoaded', function(e){
    inAadress.pointAddressXY(6585772, 539399); 
});
```

#### 5.1.11. pointAddressLonLat(lon, lat)

Võimalus koordinaatide järgi pärida aadresse. Andes ette geograafilised koordinaadid lon ja lat, tehakse päring ja kuvatakse kaardile antud kohast leitud aadress.

```javascript
var inAadress = new InAadress({"mode":1,"container":"inAadress", "baseLayers":["ALUSKAART"],"defaultBaseLayer":"ALUSKAART"});
document.addEventListener('inaadressLoaded', function(e){
    inAadress.pointAddressLonLat(24.693720710505183, 59.40802641572147); 
});
```

#### 5.1.12. saveMap()

Võimalus salvestada hetkel kuvatav kaardipilt. Pilt tagastatakse Data-URL formaadis sündmusega „mapPictureReady“.

```javascript
inAadress.saveMap();
document.addEventListener('mapPictureReady', function(e){
    console.log(e.detail); 
});
```

#### 5.1.13. printMap()

Võimalus salvestada hetkel kuvatav kaardipilt ilma sündmuseta sünkroonselt. Funktsioon tagastab pilti Data URL’i.

```javascript
console.log(inAadress.printMap());
```

#### 5.1.14. updateSize()

Juhul kui kaardiga In-AKS komponent on selle loomisel vaikimisi peidetud, siis tuleb selle nähtavaks tegemisel kutsuda välja antud funktsioon, et kaart ennast värskendaks. Sama funktsiooni poole tuleb pöörduda ka siis kui muudetakse programselt In-AKS konteineri suurust.

### 5.2. Sündmused

Erinevate tegevuste peale saadetakse In-AKS komponendi poolt välisele süsteemile customEvent sündmuseid.︄

#### 5.2.1. mapPictureReady

Sündmus kutsutakse välja peale meetodi „saveMap“ väljakutset kui kaardipilt on valmis. Sündmusega antakse kaasa kaardipilt Data-URL formaadis.

#### 5.2.2. mapNavigate

Sündmus kutsutakse välja peale igat kaardil navigeerimist.︂ Kaasa antakse kaardi BBOX kujul `[minx, miny, maxx, maxy]`.

```javascript
document.addEventListener('mapNavigate', function(e){
    alert("Kaardi BBOX:"+ e.detail); 
});
```

#### 5.2.3. inaadressLoaded

Sündmus kutsutakse välja kui In-AKS komponent on esialgse laadimise lõpetanud.⁣ Antud sündmus on kasulik,⁬ kui kasutatakse kaardiga komponenti (mode väärtus ei ole 3) ning kohe peale komponendi loomist soovitakse selle poole mõne funktsiooniga pöörduda.︉

#### 5.2.4. addressSelected

Antud sündmus kutsutakse välja järgmiste tegevuste peale:

- Kasutaja on sisestanud aadressiotsingu väljale aadressi ning valinud tulemuste loendist aadressi;⁡
- Kasutaja vajutab kaardil olevale aadressi markerile (oranž tähega marker);︃
- Kasutaja valib korterite loendist korteri;︍
- Kasutaja valib korterite loendist valiku „muu“, sisestab avanevasse lahtrisse korteri numbri ja vajutab „ok“ nuppu;
- Kasutaja klikib kaardil kohal, kust leitakse üks objekt;
- Kasutaja klikib kaardil kohal, kus paikneb mitu sama liiki objekti, kasutaja valib loetelust sobiva objekti ja vajutab „valin aadressi“ nuppu.

```javascript
document.addEventListener('addressSelected', function(e){
    var info = e.detail; 
    alert("valitud aadress:"+ info.aadress); 
});
```

#### 5.2.5. noResultXY

Kui kasutaja klikib hiirega kaardil või pöördutakse In-AKS funktsioonide „pointAddressXY“ või „pointAddressLatLon“ poole ning punkti järgi päring ei tagasta ühtegi objekti, edastab In-AKS välisele süsteemile selle sündmuse.

### 5.3. Sündmuste namespace tugi

In-AKS komponendile on lisatud namespace'i tugi,⁬ mis tähendab, et lehele võib lisada ka mitu In-AKS otsinguvälja.︅ Sel juhul eristatakse üheaegselt kasutusel olevate In-AKS otsinguväljade väljasaadetavad sündmused.︆

```javascript
var inAadress1 = new InAadress({"mode":"3", "container":"inAadress1","nocss": false,"namespace":"inAdsYks"}); 
var inAadress2 = new InAadress({"mode":"3", "container":"inAadress2","nocss": false,"namespace":"inAdsKaks"});

document.addEventListener('addressSelected.inAdsYks', function(e){
    console.log("esimese komponendi vastus"); 
});
document.addEventListener('addressSelected.inAdsKaks', function(e){
    console.log("teise komponendi vastus"); 
});
```

### 5.4. Sisendi kirjeldus

In-AKS komponendi loomisel tuleb ette anda JavaScript objekt,‌ mis kirjeldab ära,‎ millises režiimis ja funktsionaalsuses In-AKS komponent töötab.﻿

| Omaduse nimetus | Kirjeldus | Kohustuslik |   |
| --- | --- | --- | --- |
| `container` | DIV elemendi „id“ väärtus, millesse In-AKS komponent paigutatakse | jah |   |
| `mode` | Millises režiimis In-AKS komponent töötab. Võimalikud väärtused: 1 – aadressiotsing koos kaardiga,︌ 2 – aadressiotsing koos kaardiga vaikimisi suletud,‌ 3 – ainult aadressiotsing, 4 – ainult kaart | jah |   |
| `searchLayers` | Millist liiki objekte otsitakse. Kui väärtus puudub, siis otsitakse aadressipõhiselt. Kui väärtus on olemas, siis otsitakse objektipõhiselt. Tegemist on Array tüüpi omadusega, mille lubatud elementideks on: „EHITISHOONE“, „KATASTRIYKSUS“, „TANAV“, „VAIKEKOHT“ ja „EHAK“ | ei |   |
| `unHoone` | Kui `searchLayers` parameeter sisaldab väärtust EHITISHOONE,︍ siis on võimalik selle parameetriga täiendavalt filtreerida otsingu tulemust selliselt,⁯ et otsitakse ainult UN tunnusega (unikaalaadressinõudega) hoonete hulgast. Võimalikud väärtused: false – otsitakse kõigist hoonetest (vaikimisi valik), true – otsitakse ainult UN tunnusega hooneid.⁭ | ei |   |
| `baseLayers` | Millised aluskaardi valikud on kaardil lubatud. Tegemist on Array tüüpi omadusega, mille lubatud elementideks on: „ALUSKAART“, „ORTOFOTO“ ja „HYBRIID“. | jah |   |
| `defaultBaseLayer` | Vaikimisi aluskaart määrab ära, milline aluskaart on vaikimisi kaardil valitud. Võimalikud väärtused on „ALUSKAART“, „ORTOFOTO“ või „HYBRIID“. | jah |   |
| `mapLayers` | Täiendavad kaardile kuvatavad kihid. Lisaks aluskaardile on võimalik kaardile kuvada ka katastriüksused ja/või aadressid. Tegemist on Array tüüpi omadusega, mille lubatud elementideks on: „KATASTRIYKSUS“ ja „AADRESSID“. | ei |   |
| `appartment` | Määrab ära, kas otsitakse ka kortereid. Võimalikud väärtused on: 0 – kortereid ei otsita (vaikimisi väärtus), 1 – kortereid otsitakse, 2 – kortereid otsitakse ning lubatud on ka mitte eksisteeriva korteri sisestamine.︍ | ei |   |
| `ads_oid` | Kui mode väärtus on 4 (ainult kaart), siis saab selle parameetriga ette anda aadressiobjekti identifikaatori (versiooniülene) väärtuste loetelu (Array), milliseid objekte kaardil kuvada.⁣ | ei |   |
| `bbox` | Kui mode väärtus on 4 (ainult kaart), siis saab selle parameetriga ette anda koordinaatide ruudu,‪ mille sisse otsingu tulemus mahutatakse („minx,miny,maxx,maxy“). Parameetri väärtuseks võib olla ka number (bbox-i kordaja). | ei |   |
| `lang` | Keele parameeter. Vaikimisi eesti keel - „et“, võimalik ka inglise keel – „en“ ja vene keel - „ru“ | ei |   |
| `fullscreenMode` | Antud parameetriga saab öelda, et In-AKS komponent kuvataks täisekraan vaates. Võimalikud väärtused on: true – täisekraan vaade, false – komponent kuvatakse nii suurelt kui on konteiner element, millesse see on kuvatud. | ei |   |
| `showScale` | Kui väärtuseks on true, kuvatakse kaardile mõõtkava. Vaikimisi väärtus on false. Parameetrit arvestatakse ainult, kui In-AKS on kasutusel koos kaardiga. | ei |   |
| `WMS` | Võimalus In-AKS kaardil kuvada täiendavaid WMS kihte. Väärtuseks on loend WMS aadressidest, milles peab sisalduma juba ka kihtide loetelu ja versiooni number. Näiteks: `["http://kaart.maaamet.ee/wms/aadressid?version=1.1.1&layers=ads_hoone,ads_hoone_aadr"]` | ei |   |
| `tools` | Võimalus kaardile kuvada täiendavaid tööriistu. Hetkel on toetatud ainult mõõtmise tööriist. Väärtuseks on tööriista nimetuste loend: `"tools": ["measure"]` | ei |   |
| `noInfo` | Kui väärtuseks on true, siis infopäringu nuppu kaardile ei kuvata. | ei |   |
| `noAddressMapSelect` | Kui väärtus on true, siis kaardil klikkides aadresse valida ei saa. | ei |   |
| `markers` | Selle parameetriga on võimalik kaardile punkte koos märgendiga kuvada. väärtuseks on objekt omadustega `bbox` ja `addresses`. Näide: `"markers": {"bbox": [538177.357, -6582037.535, 546223.513, -6588825.564], "addresses": [{"x": "6583487.10", "y": "538847.87", "title": "Punkti märgend"}]}` | ei |   |
| `ihist` | Kas otsida ka ajaloolistest aadressidest. Väärtuseks on aasta number, millest alates aadresse otsitakse. Kui parameeter puudub, siis vaikimisi otsitakse ka kõigist ajaloolistest aadressidest. Kui väärtuseks on 0, siis ajaloolistest aadressidest ei otsita.‪ | ei |   |
| `labelMode` | Kui „markers“ parameetriga on kaardile punktid kuvatud, siis antud parameetriga on võimalik määrata, kas kuvada „title“ parameetri väärtust märgendina, kohtspikrina või nii märgendi kui ka kohtspikrina. Viimasel juhul kuvatakse „title“ väärtus nii kohtspikrisse kui ka märgendisse ja soovides neis erinevat teksti kuvada, peab „title“ väärtusesse lisama püstkriipsu (\` | \`). Siis kuvatakse püstkriipsule eelnev tekst märgendisse ja järgnev tekst kohtspikrisse.︂ Parameetri võimalikud väärtused on „tooltip“, „label“ ja „label-tooltip“. | ei |
| `focus` | Väärtuse true korral aktiveeritakse komponendi kuvamisel otsingulahter. Vaikimisi väärtus false. | ei |   |
| `hideResult` | Väärtuse false korral otsingu tulemuste loend jääb avatuks peale aadressi valikut. Vaikimisi väärtus true ja otsingu tulemuste loend suletakse. | ei |   |
| `valueField` | Väärtuse false korral ei väärtustata otsingulahtrit valitud aadressiga. Vaikimisi väärtus true ja otsingulahter väärtustatakse. | ei |   |
| `langChange` | Väärtuse true korral kuvatakse kaardiga komponendil kaardi peale keele valik. Vaikimisi väärtus false. | ei |   |
| `keyboard` | Väärtuse false korral ei ole võimalik noole klahvidega otsingu tulemuste loendis liikuda ja enter klahviga teha valikut. Vaikimisi väärtus on true. | ei |   |
| `displayGeom` | Väärtuse „marker“ puhul kuvatakse valitud objektid kaardile alati markeriga tähistatult. Väärtuse „geometry“ puhul kuvatakse kaardile alati objekti ruumikuju. Kui parameeter puudub, siis kuvatakse kaardile mõlemad, nii marker kui ka objekti ruumikuju. | ei |   |
| `displayGray` | Kui tegemist on objektipõhise otsinguga, siis kuvatakse vaikimisi otsingu tulemuste loendis ja ka kaardil katastriüksused ja mitte-UN hooned halli tooniga. Kui on soov kõiki objekte võrdselt tava toonides kuvada, siis tuleb antud parameeter väärtustada „false“ väärtusega. | ei |   |
| `tech` | Võimalus välistada vastusest tehnilised aadressid (väärtus false), vaikimisi true. | ei |   |
| `iTappAsendus` | Võimalus tagada diakriitikutega tähtedega sõnade leitavus (väärtus true), vaikimisi false. | ei |   |
| `ky` | Väärtuse true korral kuvatakse vastusesse ka ootel olekus katastriüksused ("olek": "O"). | ei |   |
| `poi` | Väärtuse true korral otsitakse ka POI objekte ja kuvatakse need vastusesse eraldi plokki. | ei |   |
| `knr` | Väärtuse true korral otsitakse ka KNR objekte ja kuvatakse need vastusesse eraldi plokki. | ei |   |
| `type` | Kui „poi“ või „knr“ parameeter on true, siis on võimalik ette anda, millist tüüpi knr ja poi objekte otsitakse. Võimalikud väärtused on: 10 - riigihaldus, 11 - haridus, 12 - tervis, 13 - vaba aeg, 14 - teenused, 15 - transport, 16 - keskkond. | ei |   |
| `help` | Väärtuse true korral või parameetri puudumisel kasutatakse aadresside otsingul assistente nagu näiteks KNR ja POI objektid. Väärtuse false korral assistente ei kasutata. | ei |   |
| `building` | Kui tegemist on kaardiga objektipõhise otsinguga ja `searchLayer` parameeter sisaldab vähemalt „KATASTRIYKSUS“ ja „EHITISHOONE“ väärtuseid, siis selle parameetri true väärtuse korral peab kasutaja alati võimaluse korral valima hoone. | ei |   |
| `inputPosition` | Kaardiga otsingu puhul saab määrata kas otsingu kast kuvatakse kaardi alla – väärtus puudub, või kaardi kohale – väärtus "top". | ei |   |
| `maPiirkond` | Kui sisendparameeter knr väärtus on true, ehk otsitakse KNR objekte, siis antud parameetri true väärtuse korral otsitakse ainult asumeid, kvartaleid, väikesaari ja osavaldu. | ei |   |
| `ietunnus` | Filtreerib otsingutulemused elamiskõlblikkuse alusel. Võimalikud väärtused: 1 — tagastatakse ainult elamiskõlblikud aadressid;︌ 0 — tagastatakse ainult elamiskõlbmatud aadressid.⁬ Ilma väärtuseta filtrit ei rakendata.⁤ Kehtib nii hoonete (EHITISHOONE) kui ka hooneosade/korterite kohta. | ei |   |
| `externalLayers` | Konfigureerib täiendavad välised andmeallikad, mis kaasatakse otsingusse. Väärtus on objekt, kus iga võti on andmeallika ID ja väärtus sisaldab omadusi `name` (String — andmeallika kuvatav nimi) ja `include` (massiiv — objekti tüüpide loend,⁡ igaüks koos `code` ja `name` väljadega). Välised tulemused tagastatakse vastuse `externalResults` väljas ning käivitavad `addressSelected` sündmuse, mille `source` väli on täidetud.⁯ Näide: `{"ds-1": {"name": "Minu allikas", "include": [{"code": "PARK", "name": "Pargid"}]}}` | ei |   |
| `spatialFilter` | Rakendab püsiva ruumifiltri kõikidele kasutajaliidese otsingutele. Aktsepteerib kas piirikasti (bbox) stringi L-EST97 formaadis "minx,miny,maxx,maxy" või GeoJSON geomeetria objekti väljadega `type` ja `coordinates` WGS84 (EPSG:4326) koordinaatides. | ei |   |
| `locationSearch` | Kui väärtus on true, küsib vidin kasutaja asukohta brauseri Geolocation API kaudu. Kui luba antakse, lisatakse tuvastatud koordinaadid igale aadressiotsingule ja tulemused sorteeritatakse kauguse järgi (lähim ees). Ei mõjuta vidina tööd, kui brauser keelab asukohale juurdepääsu. Kasutaja asukoht kuvatakse kaardil sinise punktina. | ei |   |

Näide:

```javascript
var inAadress = new InAadress({
    "container":"InAadressDiv", "mode":1, "ihist":"2000", "showScale":true, "tools":["measure"], 
    "focus":true, "ky":true, "iTappAsendus":true, "langChange":true, 
    "searchLayers":["KATASTRIYKSUS","TANAV","EHITISHOONE"], "help":true, "displayGeom":"geometry", 
    "defaultBaseLayer":"HYBRIID", "baseLayers":["ALUSKAART","ORTOFOTO","HYBRIID"], "ehak":"37", 
    "mapLayers":["KATASTRIYKSUS"], "poi":true, "knr":true, "maPiirkond":true, "type":["14","15"], 
    "appartment":1, "lang":"et"
});
```

### 5.5. Väljundi kirjeldus

Erinevate tegevuste peale saadetakse välisele süsteemile andmed kasutajapoolt valitud aadressiobjektide kohta.﻿ Andmed edastatakse DOM customEvent sündmuse kaudu.﻿ Sündmuse nimeks on `addressSelected` ja kaasa antakse JavaScript objekt,⁣ mis sisaldab aadressiandmeid.‎

#### 5.5.1. Objektipõhise otsingu väljund

Objektipõhise otsingu puhul ja samuti ka kaardilt objekti valiku puhul on JavaScript objekti JSON struktuur järgmine:

```json
{
  "aadress": "Harju maakond, Tallinn, Põhja-Tallinna linnaosa, Kolde pst 10",
  "paadress": "Kolde pst 10, Põhja-Tallinna linnaosa, Tallinn, Harju maakond",
  "lahiaadress": "Kolde pst 10",
  "liik": "EE",
  "orig_tunnus": "101037029-4",
  "ads_oid": "EE03730243",
  "adob_id": "9686683",
  "adr_id": "2205045",
  "koodaadress": "377840614000004CW000061FL00000000",
  "ehakmk": "37",
  "ehakov": "784",
  "ehak": "614",
  "kood4": "",
  "kood5": "04CW",
  "kood6": "",
  "kood7": "61FL",
  "kvaliteet": "tapne_lahiaadress",
  "maakond": "Harju maakond",
  "omavalitsus": "Tallinn",
  "asustusyksus": "Põhja-Tallinna linnaosa",
  "vaikekoht": "",
  "liikluspind": "Kolde pst",
  "nimi": "",
  "aadress_nr": "10",
  "un_tunnus": "1",
  "asum": "Pelgulinna asum",
  "sihtnumber": "10412",
  "poid": [],
  "x": "6589583.58",
  "y": "540669.36",
  "b": "59.442122",
  "l": "24.716798",
  "primary": "true",
  "e_tunnus": "1"
}
```

Kui lubatud on ka korteri otsing ja kasutaja on korterit otsinud,︃ siis väljundis on korteri andmed.⁭ Näide:

```json
{
  "aadress": "Harju maakond, Tallinn, Mustamäe linnaosa, Mustamäe tee 161-7",
  "paadress": "Mustamäe tee 161-7, Mustamäe linnaosa, Tallinn, Harju maakond",
  "lahiaadress": "Mustamäe tee 161-7",
  "liik": "ER",
  "kort_nr": "7",
  "orig_tunnus": "101021169-2185990",
  "un_tunnus": "1",
  "koodaadress": "37784048200000JVC00003DGJAM840000",
  "ehakmk": "37",
  "ehakov": "784",
  "ehak": "482",
  "kood4": "",
  "kood5": "0JVC",
  "kood6": "",
  "kood7": "3DGJ",
  "kood8": "AM84",
  "kvaliteet": "tapne_nr",
  "maakond": "Harju maakond",
  "omavalitsus": "Tallinn",
  "asustusyksus": "Mustamäe linnaosa",
  "vaikekoht": "",
  "liikluspind": "Mustamäe tee",
  "nimi": "",
  "aadress_nr": "161",
  "ads_oid": "ER01730094",
  "hoone_ads_oid": "EE01655830",
  "adob_id": "6557720",
  "adr_id": "2208199",
  "asum": "Mustamäe asum",
  "sihtnumber": "12913",
  "poid": [],
  "x": "6585681.31",
  "y": "538902.90",
  "b": "59.407255",
  "l": "24.684972",
  "primary": "true"
}
```

Omaduste kirjeldused:

| Omaduse nimetus | Kirjeldus |
| --- | --- |
| `aadress` | Objekti täisaadress |
| `paadress` | Objekti täisaadress pööratud kujul |
| `lahiaadress` | Objekti lähiaadress |
| `liik` | Objekti liigi kood In-AKS infosüsteemis |
| `orig_tunnus` | Objekti tunnus |
| `ads_oid` | Aadressiobjekti identifikaatori väärtus (versiooniülene) |
| `adr_id` | Aadressi tehniline identifikaator In-AKS-is |
| `adob_id` | Aadressiobjekti identifikaatori väärtus |
| `hoone_ads_oid` | Kui leitud objekt on hooneosa (korter), siis on antud parameetris ära näidatud hoone ads_oid väärtus, milles antud hooneosa paikneb. |
| `un_tunnus` | Näitab, kas on tegemist unikaalaadressinõudega objektiga. |
| `kort_nr` | Korteri number |
| `uus_kort` | Kas tegemist on korteriga, mida In-AKS-is ei eksisteeri. |
| `koodaadress` | Aadressi moodustavate klassifikaatorite koodidest moodustatud kood |
| `ehak` | Asustusüksuse EHAK kood, ilma eesolevate nullideta |
| `ehakov` | Omavalitsuse EHAK kood, ilma eesolevate nullideta |
| `ehakmk` | Maakonna EHAK kood, ilma eesolevate nullideta |
| `kood4` | Väikekoha kood |
| `kood5` | Liikluspinna kood |
| `kood6` | Nime kood |
| `kood7` | Aadressi numbri kood |
| `kood8` | Korteri numbri kood |
| `maakond` | Maakonna nimetus |
| `omavalitsus` | Omavalitsuse nimetus |
| `asustusüksus` | Asustusüksuse nimetus |
| `vaikekoht` | Väikekoha nimetus |
| `liikluspind` | Liikluspinna nimetus |
| `nimi` | Nimi |
| `aadress_nr` | Aadressi number |
| `x` | Objekti viitepunkti 7-kohaline L-EST x-koordinaat |
| `y` | Objekti viitepunkti 6-kohaline L-EST y-koordinaat |
| `b` | Objekti viitepunkti geograafiline koordinaat - põhjalaius |
| `l` | Objekti viitepunkti geograafiline koordinaat - idapikkus |
| `mapx` | Kui kasutaja klikkis kaardil ja valis objekti, siis väljundis on ka valitud koha matemaatiline L-EST x-koordinaat (7-kohaline) |
| `mapy` | Kui kasutaja klikkis kaardil ja valis objekti, siis väljundis on ka valitud koha matemaatiline L-EST y-koordinaat (6-kohaline) |
| `paralleelaadress` | Kui tegemist on paralleelaadressiga (tulemis leidub rohkem kui 1 objekt sama In-AKS_OID väärtusega), siis väärtuseks on paralleel aadress (eraldajaks kaks kaldkriipsu „//“). Kui objekte on ainult üks, siis omadus puudub. |
| `seotud` | Ülejäänud sama In-AKS_OID väärtusega objektid. Kui objekte on ainult 1, siis omadus puudub.‍ |
| `asum` | Asumi nimetus |
| `sihtnumber` | Postiindeks |
| `poid` | Huviobjektid |
| `e_tunnus` | Näitab, kas aadressiobjekt on elamiskõlblik. Väärtus 1 tähendab kõlblikku, 0 mittekõlblikku. Esineb nii hoonete kui ka hooneosade/korterite tulemustes. |

#### 5.5.2. Aadressipõhise otsingu väljund

Aadressipõhise otsingu puhul on JavaScript objekti JSON struktuur järgmine (massiiv objektidest, sarnane eelmisele, kuid sisaldab lisaks `primary` ja `seotud` välju paralleelaadresside puhul).‪

#### 5.5.3. Väliste andmeallikate tulemuste väljund

Kui `externalLayers` on konfigureeritud, sisaldab vastuse objekt lisaks `addresses` väljale ka `externalResults` välja. Iga kirje `externalResults` massiivis esindab ühte andmeallikat ja selle leitud tulemusi.⁪

```json
{
  "addresses": [...],
  "externalResults": [
    {
      "id": "ds-1",
      "name": "Minu allikas",
      "results": [
        {
          "id": "obj-123",
          "displayText": "Näidis asukoht",
          "featureType": "PARK",
          "featureTypeName": "Pargid",
          "point": {"x": 540000, "y": 6585000},
          "bbox": "539000,6584000,541000,6586000",
          "address": "Tallinn",
          "attributes": {"pindala": 12.5}
        }
      ]
    }
  ]
}
```

Kui kasutaja valib loendist välise tulemuse,︎ käivitatakse `addressSelected` sündmus järgmise struktuuriga:

```javascript
document.addEventListener('addressSelected', function(e){
    var info = e.detail;
    if(info.source){
        // Väline tulemus
        console.log(info.source); // andmeallika ID
        console.log(info.sourceName); // andmeallika kuvatav nimi
        console.log(info.id); // tulemuse objekti ID
        console.log(info.displayText); // tulemuse kuvatav tekst
        console.log(info.featureType); // objekti tüübi kood
        console.log(info.featureTypeName); // objekti tüübi nimi
        console.log(info.point); // { x, y} L-EST97 koordinaatides
        console.log(info.attributes); // välise andmeallika lisaväljad
    }
});
```

---

## 6. In-AKS redaktor API

In-AKS komponenti on võimalus kasutada ka lihtsa redaktor komponendina.‍ Selleks tuleb `inaadress.min.js` skripti asemel kasutada `editor.min.js` skripti.

```html
<script type="text/javascript" src="https://aks.geoportaal.ee/inaks/inaadress/js/editor.min.js"></script>
```

### 6.1. Joonistamine ja redigeerimine

Antud komponent võimaldab kaardil lihtsaid kujusid joonistada.⁮ Käivitades redaktor komponendi on kaardile täiendavalt kuvatud joonistamise ja redigeerimise nupud.︍ Sisendparameetriga `drawing` saab komponendile öelda,︇ et joonistamise nupp oleks käivitamisel vaikimisi sees.‌ Sisendparameetriga `geomType` tuleb komponendile öelda,︅ millist tüüpi objektide (punkt, joon või pind) lisamine on lubatud (väärtuseks saab olla vaid üks neist) ning lisaks parameetriga `multiGeom` saab ette anda,‬ kas on lubatud multipoint,︂ -line või -polygon objektide joonistamine.︊ Parameetriga `format` tuleb ette anda,︆ millises formaadis geomeetriat hoitakse (väärtused GML, KML või GeoJSON) ning `editStyle` parameetriga redigeeritava objekti kujundus.⁮

Joonistamise režiimis saab kaardil punkte lisada.︄ Joonistamise lõpetab topelt klikk.︎ Peale joonistamise lõpetamist saadetakse välisele süsteemile sündmus `featureAdded` koos joonistatud kuju ja hetke BBOX-iga.⁬ Valides redigeerimise tööriista on võimalik olemasolevaid kujusid redigeerida valides multigeomeetria puhul esmalt objekti ja siis on võimalik punkte lisada,︎ muuta ja kustutada.﻿ Kuju nihutamiseks on eraldi tööriist.︇ Samuti on pööramiseks eraldi tööriist.︉ Kuju kustutamiseks tuleb sisse lülitada kustutamise nupp ja seejärel klikkides kuju peal,︇ mida soovitakse kustutada.︇ Peale igat redigeerimist saadetakse välisele süsteemile sündmus `featureModified` koos geomeetriaga.

### 6.2. Olemasoleva kuju taas kuvamine kaardile

Olemasoleva kuju redigeeritavana kaardile kuvamiseks on In-AKS redaktor komponendil sisendparameeter `geomObject`, millega antakse edasi GML,⁡ KML või GeoJSON formaadis redigeeritava objekti geomeetria ja soovi korral ka tärkandmed.︌ Juhul kui väärtuseks on mitu objekti,⁣ kuvatakse kaardile vaid esimene ja teisi ignoreeritakse.⁯ Lisaks antakse kaasa kujundus parameetriga `editStyle` ja geomeetria formaat parameetriga `format`.

Kui redaktor komponent on juba loodud,︈ siis saab redigeeritava objekti anda ette funktsiooniga `setGeomObject(geomObject, fit)`. Antud funktsiooni poole pöördudes eelmine redigeeritav objekt eemaldatakse ja asendatakse uuega,︍ `fit` parameetriga saab ette anda,‬ kas redigeeritav objekt ka mahutada.⁯

### 6.3. Kujundus

In-AKS redaktor komponendil on kujunduse jaoks sisendparameeter `editStyle`, millega antakse ette redigeeritava objekti kujundus.⁮ Ette saab anda joone laiuse,‪ joone värvi, joone läbipaistvuse, täitevärvi ja täite läbipaistvuse.⁯ Punktobjekti puhul saab ette anda ikooni sümboli url'i,⁤ tema kõrguse ja laiuse ning punkti suhtes paiknemise.︋

Kui tegemist on KML või GeoJSON formaadis objektiga,‭ siis saab anda objekti kujunduse edasi ka KML või GeoJSON andmetes.⁣ KML formaadi puhul on toetatud LineStyle (joone kirjeldus), PolyStyle (pinna kirjeldus) ja IconStyle (punkti kirjeldus) kirjeldused. Ja kujundus elementidest strokeColor (joone värv), strokeWidth (joone laius), fillColor (täitevärv). Ikooni elementidest on toetatud scale (suurendus), href (ikooni url), hotSpot (ikooni paiknevus), w (laius) ja h (kõrgus).

GeoJSON formaadi puhul saab kujunduse ette anda `features` objekti `style` parameetriga. Toetatud on järgmised omadused: `fill`, `fill-opacity`, `stroke`, `stroke-opacity`, `stroke-width`, `marker`, `marker-width`, `marker-height`, `marker-x` ja `marker-y`.

### 6.4. Sisendi kirjeldus

In-AKS redaktor komponendi loomisel tuleb ette anda JavaScript objekt.‌ Antud punktis on välja toodud vaid redaktor komponendiga seotud sisendparameetrid.⁠ Kõik In-AKS komponendi sisendparameetrid kehtivad ka redaktor komponendi jaoks v.﻿a.︍ `mode` parameeter, mida ei pea kaasa andma ning mille väärtuseks on vaikimisi 1.

| Omaduse nimetus | Kirjeldus | Kohustuslik |
| --- | --- | --- |
| `format` | Mis formaadis geomeetriat hoitakse. Võimalikud väärtused on: GML, GeoJSON või KML | Jah |
| `geomType` | Millist tüüpi geomeetrate joonistamine on lubatud. Võimalikud väärtused on: point, line või polygon. Kui väärtus puudub, siis joonistamine ja redigeerimine pole lubatud | ei |
| `multiGeom` | Kas on lubatud vastavalt geomType väärtusele multipoint, multiline või multipolygon geomeetriad. Kui väärtus on true, siis on lubatud, false puhul ei ole lubatud. | ei |
| `drawing` | Kas joonistamise tööriist on vaikimisi sisse lülitatud. Vaikimisi false. | ei |
| `editStyle` | Redigeeritava objekti kujundus. Väärtuseks on objekt parameetriga `fillColor`, `fillOpacity`, `strokeColor`, `strokeOpacity`, `strokeWidth`. Punktobjekti puhul on `icon` objekt parameetritega `externalGraphic`, `graphicWidth`, `graphicHeight`, `graphicXOffset` ja `graphicYOffset`. | ei |
| `geomObject` | Antud parameeter on olemasoleva objekti kaardile kuvamiseks ja redigeerimiseks. Väärtuseks on KML, GML või GeoJSON formaadis andmed. GML on toetatud nii versioon 2 kui ka 3.1.1 (väljundisse antakse GML puhul alati versioon 3.1.1). | ei |
| `vectorObjects` | Antud parameetriga saab ette anda tausta kihile kuvatavad vektorobjektid. Väärtuseks on objekt parameetritega `features` (objektid) ja `style` (kujundus). | ei |
| `mode` | Millises režiimis In-AKS redaktor komponent töötab. Võimalikud väärtused: 1 – aadressiotsing koos kaardiga,︌ 2 – aadressiotsing koos kaardiga vaikimisi suletud,‌ 4 – ainult kaart. Vaikimisi väärtus 1. | ei |
| `noInfo` | Kui väärtuseks on true, siis infopäringu nuppu kaardile ei kuvata. | ei |
| `noAddressMapSelect` | Kui väärtus on true, siis kaardil klikkides aadresse valida ei saa. | ei |
| `labelMode` | Kas kuvada objektidele atribuudi „name“ olemasolul selle väärtus kohtspikrina („tooltip“), mis kuvatakse hiirega objekti peale liikudes või märgendina „label“, mis koguaeg nähtaval. Vaikimisi väärtuseks on „tooltip“. | ei |
| `extractStyles` | Saab kasutada siis kui format parameetri väärtus on KML. Väärtuse true korral loetakse stiilid KML andmetest või kui need seal puuduvad, kuvatakse objekt valgena. Väärtuse false puhul kasutatakse editStyle parameetris olevaid stiile või nende puudumisel vaikimisi stiile. | ei |

Näide redaktori loomine redigeerimise režiimis:

```javascript
var editor = new InAadressEditor({
    "container": "inAadressEditor", 
    "searchLayers": ["EHAK","TANAV","KATASTRIYKSUS", "EHITISHOONE"], 
    "appartment": 2, 
    "defaultBaseLayer": "ALUSKAART", 
    "baseLayers": ["ALUSKAART","ORTOFOTO","HYBRIID"], 
    "mapLayers": ["KATASTRIYKSUS"], 
    "format": "GeoJSON", 
    "drawing": true, 
    "geomType": "polygon",
    "multiGeom": false,
    "editStyle": {
        "fillColor": "#FF0000", 
        "fillOpacity": "0.5", 
        "strokeColor": "#000000", 
        "strokeOpacity": "0.9", 
        "strokeWidth": "2"
    }
});
```

### 6.5. Funktsioonid

#### 6.5.1. setGeomObject(geomObject, fit)

Funktsioon, millega saab redaktorisse lugeda objekti, andes kaasa objekti andmed KML, GML või GeoJSON formaadis ning kas objekt ka mahutada või mitte.

#### 6.5.2. setVectorObjects(features, style, fit)

Funktsioon, millega saab taustakihile kuvada objektid, andes kaasa objekti andmed KML, GML või GeoJSON formaadis, kujunduse ning kas objektid ka mahutada või mitte.

#### 6.5.3. getInADS()

Tagastab in-ADS objekti. Funktsiooni poole saab pöörduda peale `inaadressLoaded` sündmust.

### 6.6. Sündmused

#### 6.6.1. featureAdded

Sündmus kutsutakse välja peale objekti joonistamise lõppu.‍ Kaasa antakse objekti andmed KML,︉ GML või GeoJSON formaadis ja kaardi BBOX kujul `[minx, miny, maxx, maxy]`. GML andmed on alati versioon 3.1.1.

#### 6.6.2. featureModified

Sündmus kutsutakse välja peale igat kuju redigeerimist (punkti lisamine, nihutamine või kustutamine,‪ samuti kuju nihutamine ja pööramine).‭ Kaasa antakse objekti andmed KML,︉ GML või GeoJSON formaadis ja kaardi BBOX kujul.︅

#### 6.6.3. featureDeleted

Sündmus kutsutakse välja kui kuju kustutatakse.⁤ Kaasa antakse kustutatava objekti andmed KML,︉ GML või GeoJSON formaadis ja kaardi BBOX kujul.︅

#### 6.6.4. featureSelected

Sündmus kutsutakse välja kui joonistamine ega redigeerimise režiim pole sisse lülitatud (nupp on välja lülitatud) ja kasutaja klikib mõne tausta kihil oleva objekti peal tingimusel,︊ et sellel objektil oli tärkandmetes ka `id` väli koos väärtusega.⁯ Kaasa antakse objekti `id` välja väärtus.

---

## 7. Gazetteer-teenuse kirjeldus

In-AKS gazetteer (JSON) teenus asub aadressil: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer`\
Teenus kasutab suhtlemiseks JSONP protokolli,​ mille parameetriks on `callback`, mis defineerib ära funktsiooni,‎ mille poole pöördutakse.︎ Teenuse poole saab pöörduda ka ilma selle parameetrita ning sellisel juhul tagastatakse JSON objekt.‎\
In-AKS gazetteer (XML) teenus asub aadressil: `https://aks.geoportaal.ee/inaks/inaadress/service`

### 7.1. Sisendi kirjeldus

Teenuste sisendparameetrid on:

| Parameetri nimetus | Kirjeldus | Kohustuslik |
| --- | --- | --- |
| `callback` | Funktsioon, mille poole pöördutakse vastuse edasiandmiseks. | jah |
| `address` | Otsitav aadresstekst. Kohustuslik v.a. juhul kui on väärtustatud parameetrid x ja y või adsoid parameeter. Väärtuseks võib olla otsitav aadresstekst, päritoluregistri tunnus või In-AKS OID. | Jah/ei |
| `adsoid` | Aadressiobjekti identifikaatori (versiooniülene) väärtuste loend, mida soovitakse otsida, eraldatuna komadega. Ei ole kohustuslik, kui on väärtustatud x ja y või address parameeter. | Jah/ei |
| `features` | Objekti liigid, millest otsitakse (eraldajaks koma). Kui väärtus puudub otsitakse aadressipõhiselt, mitte objekti liigipõhiselt. Parameetrit võib kasutada koos nii address parameetriga kui ka matemaatilise L-EST x (6-kohaline, vastab geograafilisele y-koordinaadile) ja matemaatilise L-EST y (7-kohaline, vastab geograafilisele x-koordinaadile) koordinaadi järgi pärides.︅ Võimalikud väärtused on: EHAK, VAIKEKOHT, KATASTRIYKSUS, TANAV ja EHITISHOONE.︄ | ei |
| `unik` | Kui väärtus on 1, tagastatakse ainult unikaalaadressinõudega objektid.︍ | ei |
| `appartment` | Kas otsitakse ka kortereid. Võimalikud väärtused: 0 – ei otsita, 1 - otsitakse kortereid, 2 – otsitakse kortereid ja tulemuses on korteri andmed ilma hoone andmeteta (vaikimisi valik). | ei |
| `results` | Maksimaalne tulemuste arv. Võimalik suurim väärtus on 100, vaikimisi väärtus on 10. Parameetrit ei arvestata kui on väärtustatud parameetrid x ja y. | ei |
| `x` | Matemaatiline L-EST x-koordinaat (6-kohaline, vastab geograafilisele y-koordinaadile),︎ mille järgi aadresse otsitakse.‍ Ei ole kohustuslik,‌ kui on väärtustatud aadress parameeter.︇ | Jah/ei |
| `y` | Matemaatiline L-EST y-koordinaat (7-kohaline, vastab geograafilisele x-koordinaadile),⁮ mille järgi aadresse otsitakse.‍ | Jah/ei |
| `adrid` | Unikaalne tehniline identifikaator. | ei |
| `ehak` | Ehak filter. | ei |
| `ihist` | Kas otsida ka ajaloolistest aadressidest. Väärtuseks aasta number, millest alates aadresse otsitakse. Kui parameeter puudub, siis otsitakse vaikimisi ka kõigist ajaloolistest aadressidest. Kui väärtuseks on 0, siis ajaloolistest aadressidest ei otsita.‪ | ei |
| `nearest` | Koos x ja y parameetriga kasutatav parameeter, mis väärtuse 1 puhul võimaldab leida etteantud punktile lähima aadressi.⁪ | ei |
| `radius` | Koos x ja y parameetriga kasutatav parameeter, mille väärtuseks on raadius meetrites. Leitakse ringi sisse jäävad aadressid. | ei |
| `geometry` | Väärtuse 1 puhul tagastatakse aadressobjektide ruumikujud (v.‍a.︎ EHAK objektid) JSON teenuses GeoJSON formaadis ja XML teenuses GML 3.2 formaadis. Parameetrit saab kasutada koos address parameetriga.⁫ | ei |
| `help` | kas kasutada aadressi otsingus Ajaloo/POI/MA piirkonna abi (väärtus 1 või parameeter puudu) või mitte (väärtus 0). 0 korral ei otsita ka lähi- ega eelajaloost ja ei arvestata ihist parameetrit.︆ Kui poi parameeter on 1, siis help=1 korral kasutatakse ainult ajaloo ja MA piirkonna abi.︊ | ei |
| `poi` | väärtuse 1 korral kuvatakse POId eraldi gruppi ja aadressi ploki osas ei kasutata POIde abi otsimisel.︋ Juhul kui POI nimeosa või alias sisaldub ka leitud aadressitekstis,⁣ siis kuvatakse leitud objekt aadressi plokis.‎ | ei |
| `knr` | väärtuse 1 korral kuvatakse KNR objektid eraldi gruppi.⁫ | ei |
| `type` | väärtuseks KOHU objekti tüüp (komaga eraldatult kui mitu), mis rakendub poi ja knr parameetriga koos kõigile KOHU objektidele ühiselt. Võimalikud väärtused on 10, 11, 12, 13, 14, 15 ja 16. | ei |
| `maPiirkond` | Juhul kui knr parameetri väärtus on 1, siis antud parameetri väärtuse 1 korral tagastatakse ainult KNR objektide hulgast vaid asumeid,⁮ kvartaleid, väikesaari ja osavaldu.︆ | ei |
| `iTappAsendus` | väärtuse 1 korral tagatakse ka diakriitikuga tähtedega sõnade leitavus.‌ | ei |
| `seos` | väärtuse 1 korral tagastatakse ka kõik leitud katastriüksusega seotud hoonete andmed või leitud hoonega seotud katastriüksuse andmed.︍ Juhul kui appartment parameetri väärtus on 1 või 2 tagastakse ka hoonega seotud hooneosade andmed.︊ Parameetrit saab kasutada koos address parameetriga.⁫ | ei |
| `seosreg` | väärtuse 1 korral tagastatakse ka objekti seosed ÄR-is ja KR-is.​ Parameetrit saab kasutada koos address parameetriga.⁫ | ei |
| `ehr1` | väärtuse 1 korral lisatakse vastusesse EHR hoone lisaandmed.⁫ Parameetrit saab kasutada koos address parameetriga.⁫ | ei |
| `ehr2` | väärtuse 1 korral lisatakse vastusesse EHR hooneosa andmed.⁬ Parameetrit saab kasutada koos address parameetriga.⁫ | ei |
| `tech` | väärtuse 0 korral ei otsita tehniliste aadresside hulgast.‎ Väärtuse puudumisel otsitakse ka tehnilisi aadresse.‪ | ei |
| `ky` | väärtuse 1 korral otsitakse ka ootel olekus katastriüksuseid ("olek": "O"). | ei |
| `hooneoid` | Hoone adsoid väärtus, mille hooneosasid soovitakse leida. | ei |

### 7.2. Väljundi kirjeldus

Gazetteer JSON teenuse väljund on JSONP formaadis.⁬

#### 7.2.1. Aadressi järgi pärides

Sisendi näidis aadressi järgi pärides: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?address=timuti+15`\
Väljund sisaldab massiivi `addresses`, kus iga element on aadressiobjekt koos väljadega nagu `pikkaadress`, `taisaadress`, `ads_oid`, `adr_id`, `adob_id`, `ehakmk`, `maakond`, `ehakov`, `omavalitsus`, `ehak`, `asustusyksus`, `liikluspind`, `aadress_nr`, `koodaadress`, `asum`, `sihtnumber`, `viitepunkt_x`, `viitepunkt_y`, `boundingbox`, `viitepunkt_l`, `viitepunkt_b`, `g_boundingbox`, `poid`, `tehn_id2`, `kvaliteet`.

#### 7.2.2. ADR_ID järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?adrid=2105345`\
Väljund sisaldab lisaks põhiandmetele ka `seosed` massiivi, mis kirjeldab seotud objekte.︌

#### 7.2.3. In-AKS_OID järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?adsoid=EE00646333`\
Tagastab kõik objektid,‪ mis jagavad sama `ads_oid` väärtust (nt paralleelaadressid või hoone koos katastriüksusega).︉

#### 7.2.4. ADOB_ID järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?address=##8723966`\
Tagastab objekti(d) vastava `adob_id` väärtuse alusel.

#### 7.2.5. HOONEOID järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?hooneoid=EE00646333`\
Väljund sisaldab massiivi `appartments`, mis loetleb hoonega seotud korterid/hooneosad koos nende `ads_oid`, `adr_id`, `adob_id` ja `koodaadress` väärtustega.

#### 7.2.6. Päritoluregistri tunnuse järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?address=101028219`\
Tagastab objektid, mille `tunnus` väli vastab sisendile.⁤

#### 7.2.7. Katastritunnuse järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?address=78408:803:7570`\
Tagastab katastriüksuse(d) vastava tunnuse alusel.‪

#### 7.2.8. Koordinaatide järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?x=540568&y=6589383`\
Tagastab aadressid, mis asuvad antud L-EST koordinaatide läheduses.︌ Sisaldab lisavälja `kaugus`.\
Kui kasutada parameetrit `nearest=1`, tagastatakse ainult etteantud punktile lähim aadress.​

#### 7.2.9. Korteri järgi pärides

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?address=Ehitajate+tee+45&appartment=1`\
Väljund sisaldab põhihoone andmeid ja massiivi `appartments`, mis loetleb hoone korterid.⁯

#### 7.2.10. Filtritega päring

Sisendi näidis: `https://aks.geoportaal.ee/inaks/inaadress/gazetteer?address=Tamme+6&results=10&appartment=1&unik=1&features=KATASTRIYKSUS,EHITISHOONE&ehak=37&ihist=1993`\
Rakendab kõiki määratud filtreid (tulemuste arv, korterid, unikaalaadress, objekti liigid, EHAK piirkond, ajaloolised aadressid).

#### 7.2.11. Seostega päring

Sisendi näidis: `...&seos=1&appartment=2`\
Väljund sisaldab lisavälju `buildings` (katastriüksusega seotud hooned) või `parcels` (hoonega seotud katastriüksused) ja `appartments` (hoonega seotud korterid).‬

#### 7.2.12. EHR ja KR seostega päring

Sisendi näidis: `...&seosreg=1&ehr2=1`\
Väljund sisaldab lisavälju `ehr` (EHR hooneosa andmed: `ehr_kood`, `ruumi_pind`, `sissepaasu_korrus`, `seisund`, `andmed_seisuga`) ja `seos_kr` (Kinnistusregistri seosed: `registrikood`, `eraomandi_nr`).

#### 7.2.13. EHR ja AR seostega päring

Sisendi näidis: `...&seosreg=1&ehr1=1`\
Väljund sisaldab lisavälju `ehr` (EHR hoone andmed: `ehitise_nimetus`, `kasutusotstarbed` jne) ja `seos_ar` (Äriregistri seosed: `registrikood`, `lisainfo`).

#### 7.2.14. KNR ja POI päring

Sisendi näidis: `...&poi=1&knr=1`\
Väljund sisaldab lisaks `addresses` massiivile ka `pois` ja `knrs` massiive. POI objektid sisaldavad `poidDetail` plokki (avalik_nimi, avalik_alias, tyyp, tyyp_nimi, andmeallikas, viitepunkt koordinaadid jne).︇ KNR objektid sisaldavad `knr_id`, `avalik_nimi`, `tyyp_nimi`, `kuju` (WKT formaadis) jne.

#### 7.2.15. Väljundi parameetrite kirjeldus

| Parameetri nimetus | Kirjeldus |
| --- | --- |
| `tehn_id` / `tehn_id2` | Tehniline id |
| `boundingbox` | Aadressiobjekti BoundingBox ehk aadressiobjekti mahutav ristküliku kujuline kast. |
| `g_boundingbox` | Aadressiobjekti BoundingBox geograafilistes koordinaatides. |
| `viitepunkt_x` | Aadressiobjekti viitepunkti 6-kohaline matemaatiline L-EST x-koordinaat,︊ vastab geograafilisele y-koordinaadile.︎ |
| `viitepunkt_y` | Aadressiobjekti viitepunkti 7-kohaline matemaatiline L-EST y-koordinaat,⁯ vastab geograafilisele x-koordinaadile.⁮ |
| `viitepunkt_b` | Objekti viitepunkti geograafiline koordinaat - põhjalaius. |
| `viitepunkt_l` | Objekti viitepunkti geograafiline koordinaat - idapikkus. |
| `ehak` | Aadressiobjekti EHAK kood. |
| `tunnus` | Aadressiobjekti tunnus originaalregistris. |
| `unik` | (väärtus 0 või 1) Tegemist on unikaalaadressinõudega objektiga.‎ |
| `liik` | Aadressiobjekti gazetteer liik (1, 2, 3, 4, E). |
| `liikVal` | Aadressiobjekti gazetteer liigi nimetus (EHAK, TANAV, VAIKEKOHT, KATASTRIYKSUS, EHITISHOONE). |
| `ads_oid` | Objekti identifikaator In-AKS-s. |
| `adob_id` | Aadressiobjekti versioonitunnus In-AKS-s. |
| `kaugus` | Kaugus leitud objekti ja etteantud punkti vahel meetrites. |
| `adr_id` | Aadressi unikaalne võti – aadressi versiooni identifikaator. |
| `koodaadress` | Koodaadress. |
| `taisaadress` | Sisaldab aadressobjekti optimeeritud täisaadressi. Paralleelaadresside korral on aadressid eraldatud kahe kaldkriipsuga. |
| `pikkaadress` | Normaliseeritud täisaadress, mis leiti otsinguteksti alusel. |
| `ipikkaadress` | Pikkaadress pööratud kujul. |
| `onkort` | Kas aadressiobjektil on kortereid (ehk kas hoones leidub hooneosasid). |
| `kort_nr` / `tahis` | Korteri number. |
| `appartments` | Korterite loend. |
| `asum` | Asumi nimetus. |
| `sihtnumber` | Postiindeks. |
| `poid` | Huviobjektid. |
| `poidDetail` | Huviobjektide detailandmete loend. |
| `buildings` | Katastriüksusega seotud hoonete loend. |
| `parcels` | Hoonega seotud katastriüksuste loend. |
| `seos_ar` | objekti seosed ÄR-is. |
| `seos_kr` | objekti seosed KR-is. |
| `ehr` | EHR hoone või hooneosa andmed. |
| `kvaliteet` | Identifikaator, mille alusel antud objekt vastusesse leiti. Võimalikud kvaliteedi väärtused on kirjeldatud punktis 7.2.16. |
| `primary` | Kui tegemist on primaarseima objektiga antud aadresside hulgas, siis on selle parameetri väärtuseks true. |
| `olek` | Objekti olek, näiteks „K“ – kehtiv, „O“ – ootel, „V“ – vananenud versioon, „T“ – tühistatud. |

#### 7.2.16. Kvaliteedi võimalikud väärtused

| Väärtus | Seletus | Salv, milles tagastatakse |
| --- | --- | --- |
| `tapne_lahiaadress` | Sisend vastab lähiaadressile, näiteks „Endla tn 4a“, mille vastus „Endla tn 4a, Kesklinna linnaosa, Tallinn, Harju maakond“. | Aadressid |
| `tapne_taisaadress` | Sisend vastab täisaadressile, näiteks „Endla tn 4a, Kesklinna linnaosa, Tallinn, Harju maakond“, mille vastus „Endla tn 4a, Kesklinna linnaosa, Tallinn, Harju maakond“. | Aadressid |
| `osaline` | Vastuses olev täisaadress sisaldab otsitavat fraasi. Näiteks otsitav fraas „Endla tn 4“ ja vastus aadress „Endla tn 41, Viljandi linn, Viljandi maakond“. Esineb kombinatsioonis teiste kvaliteedi väärtustega. | Aadressid, POId, KNR |
| `lahiajalugu` | Vastus leiti lähiajaloost (aadressi muudatused alates aastast 2011). | aadressid |
| `eelajalugu` | Vastus leiti eelajaloost (aadressi muudatused enne aastat 2011). | aadressid |
| `poi` | Vastus leiti huviobjekti (point of interest) kaudu. | aadressid |
| `ajalky` | Tegemist on kehtetu katastriüksusega ning vastuses on selle kehtetu katastriüksuse viitepunktis asuva kehtiva katastriüksuse andmed ning kehtetu katastriüksuse kuju või viimase puudumisel viitepunkt. | aadressid |
| `koord` | Vastus leiti koordinaatide järgi. | aadressid |
| `ma-piirkond` | Vastus leiti mitteametliku piirkonna andmetest. | aadressid |
| `adsoid, adrid, adobid` | Tähpsed vasted identifikaatorite järgi. | aadressid |
| `origtunnus` | Objekti originaalregistri tunnuse või koodi alusel leitud vaste. | aadressid |
| `osaline-tunnus` | Vastus leiti osalise tunnuse põhjal. | aadressid |
| `sihtnumber` | Vastus leiti sihtnumbri filtriga. | aadressid |
| `synonyymid` | Vastus on leitud sünonüümi järgi. | aadressid |
| `paralleelaadress` | Leitud paralleelaadresside järgi / Optimeeritud täisaadressi järgi. | aadressid |
| `tapne_nr` | Näiteks „Ehitajate tee 139a“ tuleb millegipärast esimesena, aga täpne on hoopis „Ehitajate tee 139“ ja viimane peab saama selle kvaliteedi märke, et on täpne numbrivaste. | aadressid |
| `tapne` | Leitakse täpne avalik nimi KOHU otsingutes. | POId, KNR |

#### 7.2.17. Vigade haldus

Vea korral tagastab gazetteer-teenus JSON objekti, kus „vea-tekst“ asemel on tekst, mis iseloomustab tekkinud veasituatsiooni:

```json
{
  "error": "vea tekst"
}
```

Vea teksti asemel võib olla ka vea kood. Veakoodi võimalikud väärtused on:

| Väärtus | Seletus |
| --- | --- |
| `LYHITXT` | Pärast lubamatute sümbolite eemaldamist ei jäänud järgi piisavalt pikka sisendit, et midagi otsida. |
| `LYHITXT2` | Pärast sobimatute sõnade eemaldamist ei jäänud järgi piisavalt sisendit, et midagi otsida. |
| `LYHITXT3` | Pärast ebaõnnestunud otsingut eemaldatud sõnade järel ei jäänud järgi piisavalt sisendit, et midagi otsida. |
| `EIEESTI` | Otsingusse sisestatud koordinaadid jäävad väljapoole Eesti piire. |
| `LIIGAYLDINE` | Päring liiga üldine - täpsustage päringut. |
| `EIEHAK` | Otsingusse sisestatud EHAK filter ei sobi. |
| `LYHIIn-AKSOID` | Otsingusse sisestatud In-AKS_OID on otsinguks liiga lühike, et midagi otsida. |
| `PIKKIn-AKSOID` | Otsingusse sisestatud In-AKS_OID on otsinguks liiga pikk, et midagi otsida. |
| `LYHITUNNUS` | Otsingusse sisestatud TUNNUS on otsinguks liiga lühike, et midagi otsida. |
| `LYHIADRID` | Otsingusse sisestatud ADR_ID on otsinguks liiga lühike, et midagi otsida. |
| `LYHIADOBID` | Otsingusse sisestatud ADOB_ID on otsinguks liiga lühike, et midagi otsida. |
| `LYHIKYTUNNUS` | Otsingusse sisestatud katastritunnus on otsinguks liiga lühike, et midagi otsida. |
| `EILIIK` | Päringu liigi piirang ei sobi – täpsustage päringut. |
| `DBERROR` / `error_500` | Juhtus ootamatu andmebaasi viga. Täpsem selgitus kirjutati logi faili, palun raporteerige viga toele aadressil [ads.abi@maaruum.ee](mailto:ads.abi@maaruum.ee) kirjeldusega vea tekkimise eelsete tegevustega ning kuupäev ja kellaaeg, millal viga tekkis. |
| \`\`\` |   |