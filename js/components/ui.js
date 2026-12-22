import React from "react";
import { createPortal } from "react-dom";
import { Link } from "react-router-dom";
import { community, selfHosted } from "../hosting";

import * as wasm from "../../crate/pkg/sandtable_bg.wasm";
import { Species } from "../../crate/pkg/sandtable";
const memory = wasm.memory;

import { height, universe, width, reset, clearCanvas, undo, redo, syncEditHistory, stepSimulation, getSimulationSpeed, setSimulationSpeed, resetPlaybackClock, startOneDay, cancelOneDay, simulationRate, getObservationRevision, getWaterEditEpoch } from "../index.js";
import EcologyMenu from "./ecologyMenu";
import { snapshot } from "../render.js";
import { svgToImageData, rgbaToSpecies } from "../convertSVG";
import Menu from "./menu";
import WorldMenu from "./worldMenu";
import { worlds } from "../worlds";
import { elementInfo } from "../element-info";
import { getLanguage, saveLanguage } from "../language";

window.species = Species;
const watchableSpot = id => [Species.Seed,Species.Plant,Species.Fungus,Species.Soil,Species.Mite,Species.Predator,Species.TreeSeed].includes(id);
const { Sentry, functions, storage, SignInButton, fetchVotedIds }=community;
// Sampled from the v0.1.105 button palette. Avoid constructing a second
// sandbox and a throwaway WebGL context before the main canvas is ready.
const colors={
  Sand:[218,174,109],Stone:[140,126,139],Soil:[153,117,84],Organic:[127,106,51],
  Wood:[119,96,84],Wall:[102,98,92],Water:[94,150,235],Ice:[194,235,239],
  Steam:[193,217,228],Cloud:[214,225,235],Gas:[249,199,199],Seed:[166,149,234],
  Plant:[128,171,75],TreeSeed:[148,127,38],Fungus:[178,162,138],Mite:[152,18,185],
  Predator:[172,39,26],Fire:[255,148,82],Lava:[220,131,88],Oil:[61,66,76],
  Acid:[217,234,23],Wind:[180,180,180],Heat:[230,100,50],Cool:[80,150,230],
  Empty:[255,245,245],Cloner:[139,98,123],Dust:[204,136,122],Rocket:[229,138,138],
};

// Display order is independent of the Rust enum and stable save IDs.
const groups = [
  ["Terrain","地形与基质",["Sand","Stone","Soil","Organic","Wood","Wall"]],
  ["Water & air","水与大气",["Water","Ice","Steam","Cloud","Gas"]],
  ["Life","生物",["Seed","Plant","TreeSeed","Fungus","Mite","Predator"]],
  ["Reactions","反应物",["Fire","Lava","Oil","Acid"]],
  ["Editing","编辑",["Wind","Heat","Cool","Empty","Cloner"]],
  ["Classic","经典",["Dust","Rocket"]],
];
const paletteName = (name, zh) => zh ? (elementInfo[name]?.zh || name) : name === "Empty" ? "Eraser" : name;
const searchWords = value => value.normalize("NFKC").toLowerCase().trim().split(/\s+/u).filter(Boolean);
const searchableNames = new Map(groups.flatMap(([, , names]) => names.map(name => [
  name, [name, name.replace(/([a-z])([A-Z])/g, "$1 $2"), paletteName(name, false), paletteName(name, true)].join(" ").toLowerCase(),
])));
const ElementButton = (name, selectedElement, setElement, language, category, first) => {
  let elementID = ({ Wind: -1, Heat: -2, Cool: -3 })[name] ?? Species[name];

  const color = "rgba("+(colors[name] || colors.Wind).join(",")+",0.25)";
  let selected = elementID == selectedElement;

  let background = "inherit";
  if (elementID == 14) {
    background = `linear-gradient(45deg, 
    rgba(202, 121, 125, 0.25), 
    rgba(169, 120, 200, 0.25), 
    rgba(117, 118, 195, 0.25), 
    rgba(117, 196, 193, 0.25), 
    rgba(122, 203, 168, 0.25), 
    rgba(185, 195, 117, 0.25), 
    rgba(204, 186, 122, 0.25))`;
    if (selected) {
      background = background.replace(/0.25/g, "1.0");
    }
  }
  return (
    <button
      className={`element-button ${first ? "group-start " : ""}${selected ? "selected" : ""}`}
      data-category={category}
      type="button"
      aria-pressed={selected}
      data-species={name}
      title={category + " · " + ((language === "zh" ? elementInfo[name]?.detail : elementInfo[name]?.description) || name)}
      key={name}
      onClick={() => {
        setElement(elementID);
      }}
      style={{
        background,
        backgroundColor: selected ? color.replace("0.25", "0.9") : color,
      }}
    >
      {"  "}
      {paletteName(name, language === "zh")}
      {"  "}
    </button>
  );
};

let sizeMap = [1, 3, 7, 19, 39];

// Reserve a square as large as the viewport height, 206px for tools and
// at least 170px for the observer. Never shrink the world merely to dock it.
const shouldDockEcology = () => window.innerWidth > window.innerHeight && window.innerWidth - window.innerHeight >= 376;

class Index extends React.Component {
  constructor(props) {
    super(props);

    this.state = {
      submissionMenuOpen: false,
      paused: !!window.paused,
      oneDayTarget:null,
      oneDayResult:null,
      simulationSpeed:getSimulationSpeed(),
      worldMenuOpen: false,
      ecologyMenuOpen: false,
      ecologyDocked: shouldDockEcology(),
      worldStorage: worlds.state,
      undoReady: universe.undo_depth()>0,
      submitting: false,
      size: 2,
      dataURL: {},
      currentSubmission: null,
      selectedElement: Species.Water,
      paletteSearchOpen: false,
      paletteQuery: "",
      dataLayer: "",
      dataSummary: null,
      language: getLanguage(),
      spot: null,
      inspectMode: false,
      panMode: false,
      lineMode: false,
      lineMouseAvailable: false,
      zoom: 1,
    };
    this.spotPoint = null;
    this.spotStamp = 0;
    window.UI = this;
    saveLanguage(this.state.language);
    //if we start in the background, pause;
    if (
      this.props.location.pathname !== "/" &&
      this.props.location.pathname !== "/school"
    ) {
      window.setTimeout(() => this.pause(), 50);
    }

    this.load();
  }

  updateEcologyLayout = () => {
    const docked = shouldDockEcology();
    document.getElementById("background").classList.toggle("ecology-docked", docked);
    if (docked !== this.state.ecologyDocked) this.setState({ecologyDocked:docked});
  };

  // Diagnose the cell under the pointer with data straight from the engine.
  probeSpot = (point,force=false) => {
    if (!point || this.state.panMode || !watchableSpot(this.state.selectedElement)) return;
    this.spotPoint = { x:Math.floor(point.x), y:Math.floor(point.y) };
    const now = performance.now();
    if (!force && now - this.spotStamp < 200) { this.spotPending=true; return; }
    this.spotStamp = now;
    this.reportSpot();
  };

  clearSpot = () => {
    if (this.state.inspectMode) return;
    this.spotPoint = null;
    if (this.state.spot) this.setState({ spot: null });
  };

  reportSpot = () => {
    this.spotPending=false;
    const point = this.spotPoint;
    if (!point || !watchableSpot(this.state.selectedElement)) {
      if (this.state.spot) this.setState({ spot: null });
      return;
    }
    this.setState({ spot: { x: point.x, y: point.y, tick:universe.simulation_ticks(), report: universe.spot_report(point.x, point.y) } });
  };

  togglePan = () => {
    this.camera?.cancel();
    this.setState(state=>({panMode:!state.panMode}),()=>{
      document.getElementById("world-view").toggleAttribute("data-pan",this.state.panMode);
      if (!this.state.panMode) this.reportSpot();
    });
  };

  updateLineMouse = () => {
    const lineMouseAvailable=!!this.lineMouseQuery?.matches;
    if(!lineMouseAvailable)this.camera?.cancelLine?.();
    this.setState(state=>state.lineMouseAvailable===lineMouseAvailable?null:{
      lineMouseAvailable,lineMode:lineMouseAvailable&&state.lineMode
    });
  };

  toggleLine = () => {
    if (!this.lineMouseQuery?.matches || !this.state.lineMouseAvailable ||
        this.state.panMode || this.state.inspectMode || this.state.selectedElement<0) return;
    this.camera?.cancelLine?.();
    this.setState(state=>({lineMode:!state.lineMode}));
  };

  chooseElement = id => {
    this.camera?.cancel();
    document.getElementById("world-view").removeAttribute("data-pan");
    this.setState(state=>({panMode:false,selectedElement:id,lineMode:id>=0&&state.lineMode,
      inspectMode:!state.panMode&&state.inspectMode&&watchableSpot(id)}),this.reportSpot);
  };

  setPaletteSearch = open => this.setState({paletteSearchOpen:open,paletteQuery:""}, () => {
    (open ? this.paletteInput : this.paletteToggle)?.focus({preventScroll:true});
  });

  toggleInspect=()=>{
    this.camera?.cancelLine?.();
    this.setState(state=>({inspectMode:!state.inspectMode}),()=>{
      if (!this.state.inspectMode) this.clearSpot();
    });
  };

  componentDidMount() {
    if("PointerEvent" in window&&typeof window.matchMedia==="function"){
      this.lineMouseQuery=window.matchMedia("(hover: hover) and (pointer: fine)");
      this.lineMouseQuery.addEventListener?.("change",this.updateLineMouse);
      this.updateLineMouse();
    }
    this.updateEcologyLayout();
    window.addEventListener("resize", this.updateEcologyLayout);
    this.unsubscribeWorlds = worlds.subscribe(worldStorage => this.setState({ worldStorage }));
    if (selfHosted) return;
    this.unregisterAuthObserver = firebase.auth().onAuthStateChanged((user) => {
      if (user && this.state.currentSubmission) {
        this.checkLiked(this.state.currentSubmission.id);
      }
    });
  }

  componentWillUnmount() {
    this.lineMouseQuery?.removeEventListener?.("change",this.updateLineMouse);
    this.camera?.cancel();
    window.removeEventListener("resize", this.updateEcologyLayout);
    document.getElementById("background").classList.remove("ecology-docked");
    if (this.unsubscribeWorlds) this.unsubscribeWorlds();
    if (this.unregisterAuthObserver) {
      this.unregisterAuthObserver();
    }
  }

  // Marks the loaded submission as liked if the signed-in user already voted.
  checkLiked(id) {
    fetchVotedIds([id]).then((voted) => {
      const { currentSubmission } = this.state;
      if (voted.has(id) && currentSubmission && currentSubmission.id === id) {
        this.setState({
          currentSubmission: { ...currentSubmission, liked: true },
        });
      }
    });
  }

  componentDidUpdate(prevProps) {
    if (
      this.props.location.pathname === "/" &&
      prevProps.location.pathname !== "/" &&
      this.state.currentSubmission
    ) {
      window.location = `#${this.state.currentSubmission.id}`;
      return;
    }
    if (
      this.props.location.pathname !== "/" &&
      prevProps.location.pathname == "/"
    ) {
      this.pause();
    }
    if (
      prevProps.location.hash === "" ||
      prevProps.location.hash != this.props.location.hash
    ) {
      this.load();
    }
  }
  openWorlds() {
    this.camera?.cancel();
    this.worldWasPaused = this.state.paused;
    this.pause();
    this.setState({ worldMenuOpen: true });
  }
  closeWorlds() {
    this.setState({ worldMenuOpen: false });
    if (!this.worldWasPaused) this.play();
  }
  toggleLanguage() {
    const language = this.state.language === "zh" ? "en" : "zh";
    saveLanguage(language);
    this.setState({ language });
  }
  togglePause() {
    if (this.state.paused) this.play(); else this.pause();
  }
  play() {
    if (window.paused) resetPlaybackClock(true);
    window.paused = false;
    this.setState({ paused: false });
  }
  pause() {
    resetPlaybackClock(true);
    window.paused = true;
    this.setState({ paused: true });
  }

  setSize(event, size) {
    event.preventDefault();
    this.camera?.cancelLine?.();
    this.setState({
      size,
    });
  }
  reset() {
    if (window.confirm(this.state.language === "zh"
      ? "清空画布并重新记录曲线？日期不变，可以撤销。"
      : "Clear the canvas and start a new graph segment? The date stays the same, and you can undo.")) {
      if (window.location.hash) window.location = "#";
      this.setState({ currentSubmission: null });
      clearCanvas();
    }
  }
  menu() {
    this.pause();
    this.setState({ submissionMenuOpen: true });
  }

  closeMenu() {
    this.play();
    this.setState({ submissionMenuOpen: false });
  }
  upload() {
    let dataURL = snapshot(universe);
    const cells = new Uint8Array(
      memory.buffer,
      universe.cells(),
      width * height * 4
    );

    // Create canvas
    let canvas = document.createElement("canvas"),
      context = canvas.getContext("2d"),
      imgData = context.createImageData(width, height);

    canvas.height = height;
    canvas.width = width;

    // fill imgData with data from cells
    // transpose for historical compatability
    for (let x = 0; x < width; x++) {
      for (let y = 0; y < height; y++) {
        let cell_index = (y + x * height) * 4;
        let img_index = (x + y * width) * 4;
        for (var i = 0; i < 4; i++) {
          if (i % 4 == 3) {
            imgData.data[img_index + i] = 255;
          } else {
            imgData.data[img_index + i] = cells[cell_index + i];
          }
        }
      }
    }
    // put data to context at (0, 0)
    context.putImageData(imgData, 0, 0);

    let cellData = canvas.toDataURL("image/png");

    this.pause();
    this.setState({
      data: { dataURL, cells: cellData },
      submissionMenuOpen: true,
    });
  }
  rateLimited() {
    var postList = JSON.parse(localStorage.getItem("postList") || "[]");
    postList = postList.filter((post) => Date.now() - 1000 * 60 * 5 < post);

    if (postList.length >= 3) {
      Sentry.captureMessage("RATELIMIT");
      return true;
    }
    return false;
  }
  submit() {
    let { title = "", data, currentSubmission } = this.state;

    let { dataURL, cells } = data;
    let { currentUser } = firebase.auth();
    if (!currentUser) {
      window.alert("Please sign in to post!");
      return;
    }
    title = title.replace(
      "[profile]",
      `https://sandspiel.club/browse/search/?user=${currentUser.uid}`
    );

    let payload = {
      title,
      image: dataURL,
      parent_id: currentSubmission?.data?.id,
      cells,
    };

    const recordPost = () => {
      var postList = JSON.parse(localStorage.getItem("postList") || "[]");
      postList = postList.filter((post) => Date.now() - 1000 * 60 * 3 < post);
      postList.push(Date.now());
      localStorage.setItem("postList", JSON.stringify(postList));
    };

    const errorMessages = {
      202: "This exact creation has already been posted.",
      301: "Please verify your email address before posting.",
      302: "Too many posts from your network today. Try again later.",
      400: "This creation couldn't be validated. Try uploading again.",
      401: "Your account has been banned from posting.",
      418: "That title isn't allowed. Please choose another.",
      429: "You're posting too fast. Wait a few minutes and try again.",
    };

    this.setState({ submitting: true });
    currentUser
      .getIdToken()
      .then((token) =>
        fetch(functions._url("api/creations"), {
          method: "POST",
          body: JSON.stringify(payload), // data can be `string` or {object}!
          headers: {
            "Content-Type": "application/json",
            Authorization: "Bearer " + token,
          },
        })
      )
      .then((res) => {
        if (!res.ok) {
          throw new Error(
            errorMessages[res.status] ||
              `Upload failed (HTTP ${res.status}). Please try again.`
          );
        }
        return res.json();
      })
      .then((response) => {
        console.log("Success:", JSON.stringify(response));
        recordPost();
        this.setState({ submissionMenuOpen: false, submitting: false });
        this.play();
      })
      .catch((error) => {
        console.error("Error:", error);
        window.alert(error.message || "Upload failed. Please try again.");
        this.setState({ submitting: false });
      });
  }

  async loadSVG(svgString) {
    const worldId = worlds.state.current?.id;
    if (!worldId || this.loadingSVG) return;
    const zh = this.state.language === "zh";
    this.loadingSVG = true;
    try {
      const { data } = await svgToImageData(svgString, width, height);
      if (window.UI !== this || this.state.worldMenuOpen || worlds.state.current?.id !== worldId ||
          location.hash || location.pathname !== "/") return;
      if (!window.confirm(zh ? "将 SVG 导入为独立世界？当前世界将保留。" :
          "Import SVG as a separate world? Your current world will be kept.")) return;
      const bytes = new Uint8Array(data.length);
      for (let i = 0; i < bytes.length; i += 4) {
        bytes[i] = rgbaToSpecies(data[i], data[i+1], data[i+2], data[i+3]);
        bytes[i+1] = Math.floor(100 + Math.random() * 50);
      }
      const created = await worlds.importSVG(bytes, worldId);
      if (created && window.UI === this && !this.state.worldMenuOpen) this.openWorlds();
    } catch (error) {
      console.warn("SVG import:", error);
      window.alert(zh ? "SVG 导入失败，当前世界未被替换。" :
        "Could not import the SVG. Your current world was kept.");
    } finally { this.loadingSVG = false; }
  }

  load() {
    if (selfHosted) return;
    let { location } = this.props;
    let id = location.hash.replace(/#/, "");
    if (id === "") {
      return;
    }
    if (width !== 300) {
      const url = new URL(window.location.href);
      url.searchParams.set("size", "300");
      window.location.replace(url.toString());
      return;
    }

    if (this.state.currentSubmission && this.state.currentSubmission.id == id) {
      return;
    }

    fetch(functions._url(`api/creations/${id}`), {
      method: "GET",
      headers: {
        "Content-Type": "application/json",
      },
    })
      .then((res) => {
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        return res.json();
      })
      .then((data) => {
        if (!data || !data.id) throw new Error("submission not found");
        storage
          .refFromURL(
            `gs://sandtable-8d0f7.appspot.com/creations/${data.id}.data.png`
          )
          .getDownloadURL()
          .then((dlurl) => {
            fetch(dlurl, {
              method: "GET",
            })
              .then((res) => res.blob())
              .then((blob) => {
                this.setState({ currentSubmission: { id, data } });
                this.checkLiked(id);

                var url = URL.createObjectURL(blob);
                var img = new Image();
                img.src = url;
                img.onload = () => {
                  var canvas = document.createElement("canvas");
                  canvas.width = width;
                  canvas.height = height;
                  var ctx = canvas.getContext("2d");

                  ctx.translate(canvas.width / 2, canvas.height / 2);
                  ctx.rotate((-90 * Math.PI) / 180);
                  ctx.scale(-1, 1.0);
                  ctx.translate(-canvas.width / 2, -canvas.height / 2);

                  ctx.drawImage(img, 0, 0);
                  var imgData = ctx.getImageData(
                    0,
                    0,
                    canvas.width,
                    canvas.height
                  );

                  const cellsData = new Uint8Array(
                    memory.buffer,
                    universe.cells(),
                    width * height * 4
                  );

                  reset();
                  window.stopboot = true;

                  for (var i = 0; i < width * height * 4; i++) {
                    cellsData[i] = imgData.data[i];
                  }
                  universe.migrate_legacy_biology();
                  universe.initialize_temperatures();
                  universe.flush_undos();
                  universe.push_undo();
                  syncEditHistory();
                  this.pause();
                };
              })
              .catch((error) => console.error("Error:", error));
          })
          .catch((error) => console.error("Error:", error));
      })
      .catch((error) => {
        console.error("Error:", error);
      });
  }
  incScore() {
    let { currentSubmission } = this.state;
    if (!currentSubmission || currentSubmission.liked) return;
    let { id } = currentSubmission;
    const { currentUser } = firebase.auth();
    if (!currentUser) {
      window.alert("Please sign in to vote!");
      return;
    }
    if (!currentUser.emailVerified) {
      window.alert(`Please verify your email ${currentUser.email} to vote!`);
      return;
    }
    // creations/:id/vote
    currentUser
      .getIdToken()
      .then((token) =>
        fetch(functions._url(`api/creations/${id}/vote`), {
          method: "PUT",
          headers: {
            "Content-Type": "application/json",
            Authorization: "Bearer " + token,
          },
        })
      )
      .then((res) => {
        if (res.status === 301) {
          // already voted: just reflect that
          if (this.state.currentSubmission?.id === id) {
            this.setState({
              currentSubmission: { ...this.state.currentSubmission, liked: true },
            });
          }
          return null;
        }
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        return res.json();
      })
      .then((data) => {
        if (data && this.state.currentSubmission?.id === id) {
          this.setState({
            currentSubmission: {
              ...this.state.currentSubmission,
              data,
              liked: true,
            },
          });
        }
      })
      .catch((e) => {
        console.error(e);
      });
  }

  // Live germination/growth diagnosis for the cell under the pointer. Values
  // come from the engine so the advice matches what the simulation does.
  renderDiagnosis(t) {
    const spot = this.state.spot;
    if (!spot) return null;
    const r = spot.report;
    const material=Species[r[0]];
    const name=r[0]===Species.Empty ? t("Empty","空格") : t(material,elementInfo[material]?.zh || material);
    const light = r[1];
    const temp = r[2];
    const soilWater = r[3];
    const soilFert = r[4];
    const cellWater = r[5];
    const cellNutrient = r[6];
    const cellEnergy = r[7];
    const blocker = r[8];
    const parts = [];
    if (soilWater >= 0) parts.push(t("Soil water", "土壤含水") + " " + soilWater + "/6");
    if (r[0]===Species.Plant) {
      const rootWater=r[11]??-1;
      parts.push(rootWater>=0
        ? t("Water near roots", "根边可取水") + " " + rootWater
        : t("No direct contact with unfrozen soil", "这格草未直接接触可取水的土壤"));
    }
    if (soilFert >= 0) parts.push(t("Fertility", "肥力") + " " + soilFert + "/15");
    parts.push(t("Light", "光照") + " " + light + "%");
    parts.push(temp + "°C");
    if (cellEnergy >= 0) {
      parts.push(t("Vigour", "活力") + " " + cellEnergy);
      parts.push(t("Water", "水分") + " " + cellWater + " · " + t("Nutrients", "养分") + " " + cellNutrient);
    }
    const age = r[9], stage = r[10];
    if(age>=0) {
      const phases = [t("juvenile", "幼年"),t("mature", "成熟"),t("aging", "衰老"),t("end of life", "寿命将尽")];
      const expiredGrassSeed = r[0]===Species.Seed && stage===3;
      const phase = (r[0]===Species.Seed || r[0]===Species.TreeSeed) ? t("seed bank", "休眠期") : phases[stage];
      parts.push(t("Age", "年龄") + " " + age*3 + t(" sim h", " 模拟小时") + (expiredGrassSeed ? "" : " · " + phase));
    }
    const hasGrowthRule = [Species.Seed, Species.TreeSeed, Species.Plant, Species.Fungus].includes(r[0]);
    const grassSeed = r[0]===Species.Seed;
    const reasons = [
      grassSeed ? t("Can attempt germination here", "此处可尝试发芽") : t("conditions suitable", "条件适宜"),
      r[0]===Species.Plant ? t("this tissue is short of water", "这处组织暂时缺水") : grassSeed ? t("seed bed lacks water", "发芽基质缺水") : t("dry soil", "土壤缺水"),
      r[0]===Species.Plant ? t("this tissue is short of nutrients", "这处组织暂时缺养分") : grassSeed ? t("seed bed lacks nutrients", "发芽基质缺养分") : t("no nutrients", "土壤缺肥"),
      t("not enough light", "光照不足"),
      t("unsuitable temperature", "温度不宜"),
      grassSeed ? t("no seed bed below", "下方没有发芽基质") : t("no moist seed bed", "缺少湿润基质"),
      t("no decomposable substrate", "缺少可分解底物"),
      t("buried too deep", "埋得过深"),
      t("fire or lava nearby", "附近有火或熔岩"),
      t("seed lifespan expired", "草籽已到寿命"),
    ];
    const diagnosis = reasons[blocker] ||
      (grassSeed ? t("germination status unavailable", "暂无法判断发芽条件") : reasons[0]);
    return (
      <p className="element-diagnosis" aria-live="off" data-tick={spot.tick}>
        {t("Tick ","模拟步 ")}{spot.tick} · ({spot.x}, {spot.y}) · {name} ·{" "}
        {parts.join(" · ")}{hasGrowthRule&&<> · <b>{diagnosis}</b></>}
      </p>
    );
  }

  render() {
    let { size, paused, selectedElement, currentSubmission, language, worldStorage } = this.state;
    const zh = language === "zh";
    const t = (en, cn) => zh ? cn : en;
    const selectedName = ({ "-1": "Wind", "-2": "Heat", "-3": "Cool" })[selectedElement] || Species[selectedElement];
    const info = elementInfo[selectedName];
    const {panMode,zoom,deviceProfile}=this.state;
    const {paletteSearchOpen,paletteQuery}=this.state;
    const tokens=paletteSearchOpen ? searchWords(paletteQuery) : [];
    const shownGroups=groups.map(([en,cn,names])=>[en,cn,names.filter(name=>
      tokens.every(term=>searchableNames.get(name).includes(term)))]);
    const results=shownGroups.flatMap(([, , names])=>names);
    const searchKey=event=>{
      if(event.nativeEvent?.isComposing||event.keyCode===229||event.altKey||event.ctrlKey||event.metaKey)return;
      if(event.key==="Escape"){event.preventDefault();event.stopPropagation();this.setPaletteSearch(false);}
      if(event.currentTarget.querySelector("input")===event.target&&event.key==="Enter"&&!event.repeat&&tokens.length&&results.length===1){
        event.preventDefault();
        const id=({ Wind:-1,Heat:-2,Cool:-3 })[results[0]] ?? Species[results[0]];
        this.chooseElement(id);this.setPaletteSearch(false);
      }
    };
    const group=groups.find(g=>g[2].includes(selectedName));
    const changeSize = (event) => {
      const next = Number(event.target.value);
      if (next === width) return;
      if (!window.confirm(zh ? "切换地图尺寸将新建或恢复对应尺寸的画布，继续？" : "Changing world size starts a new world. Continue?")) return;
      const url = new URL(window.location.href);
      url.searchParams.set("size", String(next));
      url.hash = "";
      window.location.assign(url.toString());
    };
    let hash =
      currentSubmission && currentSubmission.id
        ? `#${currentSubmission.id}`
        : "";
    const inlineData = this.state.ecologyMenuOpen && !this.state.ecologyDocked;
    const ecologyPanel = <EcologyMenu language={language} universe={universe} observationRevision={getObservationRevision} waterEditEpoch={getWaterEditEpoch} worldIdentity={worldStorage.current?.id || currentSubmission?.id || null} dataLayer={this.state.dataLayer} dataSummary={this.state.dataSummary} chooseLayer={id=>this.setState(s=>({dataLayer:id,dataSummary:id===s.dataLayer?s.dataSummary:null}))} paused={paused} speed={this.state.simulationSpeed} simulationRate={simulationRate} setSpeed={value=>this.setState({simulationSpeed:setSimulationSpeed(value)})} togglePause={()=>this.togglePause()} step={stepSimulation} oneDayTarget={this.state.oneDayTarget} oneDayResult={this.state.oneDayResult} startOneDay={startOneDay} cancelOneDay={cancelOneDay} docked={this.state.ecologyDocked} close={()=>this.setState({ecologyMenuOpen:false})}/>;
    return (
      <React.Fragment>
        {this.state.ecologyDocked && createPortal(ecologyPanel, document.getElementById("ecology-dock"))}
        <div className={"game-panel"+(inlineData?" data-panel-open":"")}>
        <div className="game-toolbar" role="group" aria-label={t("Simulation controls", "模拟控制")}>
        <button
          aria-label={paused ? t("Play", "播放") : t("Pause", "暂停")}
          onClick={() => this.togglePause()}
          className={paused ? "selected" : ""}
        >
          {paused ? (
            <svg height="20" width="20" id="d" viewBox="0 0 300 300">
              <polygon id="play" points="0,0 , 300,150 0,300" />
            </svg>
          ) : (
            <svg height="20" width="20" id="d" viewBox="0 0 300 300">
              <polygon id="bar2" points="0,0 110,0 110,300 0,300" />
              <polygon id="bar1" points="190,0 300,0 300,300 190,300" />
            </svg>
          )}
        </button>

        {!selfHosted && width === 300 && !window.location.pathname.includes("school") && (
          <>
            <button onClick={() => this.upload()}>{t("Upload", "上传")}</button>
            <Link
              to={{
                pathname: "/browse/",
                hash,
              }}
            >
              <button>{t("Browse", "浏览")}</button>
            </Link>
          </>
        )}

        <button className="clear-canvas" onClick={() => this.reset()}>{t("Clear canvas", "清空")}</button>
        <Link
          to={{
            pathname: "/info/",
            hash,
          }}
        >
          <button>{t("Info", "说明")}</button>
        </Link>

        <button type="button" className="language-toggle" aria-label={t("Switch to Chinese", "切换为英语")} onClick={() => this.toggleLanguage()}>{zh ? "EN" : "中文"}</button>
        {this.props.location.pathname === "/" && !this.props.location.hash ? (
          <button type="button" className="world-manager-button" title={worldStorage.current?.name || t("Manage worlds", "管理世界")} aria-label={t("Manage worlds", "管理世界")} onClick={() => this.openWorlds()}>{t("Worlds", "世界")}{worldStorage.status === "error" ? " !" : ""}</button>
        ) : <select className="world-size" aria-label={t("World size", "地图大小")} value={width} onChange={changeSize}><option value={300}>300 × 300</option><option value={450}>450 × 450</option></select>}
        </div>
        {!selfHosted && width !== 300 && <p className="world-note">{t("Sharing: classic size only.", "仅经典尺寸支持分享。")}</p>}
        <div className="brush-controls" role="group" aria-label={t("View, brush and edit history", "视图、画笔与编辑历史")}>
        <button type="button" className="pan-button" aria-pressed={panMode} onClick={this.togglePan}
          aria-label={t("Pan without drawing","空手移动视图")} title={t("Pan without drawing","空手移动视图")}>
          {t("Pan","空")}
        </button>
        {panMode ? <span className="camera-tools">
          <button type="button" aria-label={t("Zoom out","缩小")} disabled={zoom<=1} onClick={()=>this.camera.zoom(.5)}>−</button>
          <output>{Number(zoom.toFixed(1))}×</output>
          <button type="button" aria-label={t("Zoom in","放大")} disabled={zoom>=8} onClick={()=>this.camera.zoom(2)}>+</button>
          <button type="button" className="home-view" onClick={()=>this.camera.zoom(0)}>{t("Reset","归位")}</button>
        </span> : <span className="sizes">
          {sizeMap.map((v, i) => (
            <button
              key={i}
              aria-label={`${t("Brush size", "画笔大小")} ${v}`}
              aria-pressed={i === size}
              className={i == size ? "selected" : ""}
              onClick={(e) => this.setSize(e, i)}
              style={{ padding: "0px" }}
            >
              <svg height="23" width="23" id="d" viewBox="0 0 100 100">
                <circle cx="50" cy="50" r={3 + v} />
              </svg>
            </button>
          ))}
        </span>}
        {!panMode&&this.state.lineMouseAvailable&&<button type="button" className="line-button" onClick={this.toggleLine}
          disabled={this.state.inspectMode||selectedElement<0} aria-pressed={this.state.lineMode}
          aria-label={t("Straight material stroke (mouse)","直线材料笔（鼠标）")}
          title={t("Mouse or trackpad: drag and release to draw a line","鼠标或触控板：拖动，松手画直线")}>
          {t("Line","直线")}
        </button>}
        <button
          type="button" onClick={undo}
          disabled={!this.state.undoReady}
          aria-label={t("Undo", "撤销")}
          title={this.state.undoReady ? t("Undo the previous edit","撤销上一次编辑") : t("No edits to undo","没有可撤销的编辑")}
          style={{ fontSize: 27 }}
        >
          ↜
        </button>
        <button type="button" onClick={redo}
          disabled={!this.state.redoReady} aria-label={t("Redo", "重做")}
          title={t("Redo the next edit checkpoint","恢复下一编辑检查点")} style={{fontSize:27}}>↝</button>
        </div>
        {inlineData ? ecologyPanel : <>
        <div className="palette-frame">
          {paletteSearchOpen ? <>
            <div className="element-palette palette-reserve" aria-hidden="true">
              {groups.flatMap(([, , names])=>names).map(name=><span key={name}/>)}
              {!this.state.ecologyDocked&&<span/>}
            </div>
            <div className="palette-find-overlay" onKeyDown={searchKey}>
              <div className="palette-search">
                <input id="palette-search" ref={node=>{this.paletteInput=node;}} type="search" autoComplete="off" spellCheck="false"
                  placeholder={t("Find an element","查找元素")} aria-label={t("Find an element","查找元素")}
                  aria-describedby="palette-search-status" value={paletteQuery} maxLength={48}
                  onChange={event=>this.setState({paletteQuery:event.target.value})}/>
                <span id="palette-search-status" role="status">
                  {results.length ? t(results.length+" found",results.length+" 项") : t("No matching elements","没有匹配的元素")}
                </span>
              </div>
              <div className="element-palette">
                {shownGroups.map(([en,cn,names])=>names.map((name,i)=>
                  ElementButton(name,panMode?null:selectedElement,this.chooseElement,language,t(en,cn),i===0)))}
              </div>
            </div>
          </> : <div className="element-palette">
            {groups.map(([en,cn,names])=>names.map((name,i)=>
              ElementButton(name,panMode?null:selectedElement,this.chooseElement,language,t(en,cn),i===0)))}
            {!this.state.ecologyDocked && <button type="button" className={"element-button ecology-button"+(this.state.dataLayer?" selected":"")} data-species="Data" aria-label={t("Ecology data","生态数据")} aria-expanded={this.state.ecologyMenuOpen} aria-pressed={!!this.state.dataLayer} onClick={()=>this.setState({ecologyMenuOpen:true})}>{t("Data","数据")}</button>}
          </div>}
        </div>
        <section className="element-description" aria-live="polite" aria-atomic="true">
          <button type="button" className="palette-search-toggle" ref={node=>{this.paletteToggle=node;}}
            aria-label={paletteSearchOpen?t("Close element search","关闭元素搜索"):t("Find an element","查找元素")} aria-expanded={paletteSearchOpen}
            aria-controls={paletteSearchOpen ? "palette-search" : undefined}
            onClick={()=>this.setPaletteSearch(!paletteSearchOpen)}>
            {t("Find","查找")}
          </button>
          {panMode ? <>
            <strong>{t("Pan","空手移动")}</strong>
            <p>{t("Zoom in, then drag. Pinch or scroll to zoom. No drawing.","放大后拖动查看。双指或滚轮缩放，不绘制。")}</p>
          </> : <>
          <strong>{zh ? (info?.zh || selectedName) : selectedName === "Empty" ? "Eraser" : selectedName}</strong>{group && <small> · {t(group[0],group[1])}</small>}
          <p>{(zh ? info?.detail : info?.description) || t("No description available yet.", "暂无说明。")}</p>
          {watchableSpot(selectedElement)&&<button type="button" className="element-inspect" aria-pressed={this.state.inspectMode} onClick={this.toggleInspect}>
            {this.state.inspectMode?t("Inspecting: tap a spot","观察中：点画布看读数"):t("Inspect without drawing","观察（不绘制）")}
          </button>}
          {this.renderDiagnosis(t)}
          </> }
        </section>

        </>}
        <div className="status-footer">
          {deviceProfile && <button type="button" id="device-profile" data-phase={deviceProfile.phase}
            disabled={paused && deviceProfile.phase!=="ready"} onClick={deviceProfile.click}>
            {deviceProfile.phase==="ready" ? t("Save JSON","下载报告") :
              deviceProfile.phase==="cancelled" ? t("Restart","重新采样") :
              (deviceProfile.phase==="warmup" ? t("Warm up","预热") :
               deviceProfile.phase==="sampling" ? t("Stop","停止") : t("Measure","采样"))
                +" "+deviceProfile.remaining+t("s","秒")}
          </button>}
          <footer id="build-version" title={document.getElementById("ui").dataset.buildCommit}>{document.getElementById("ui").dataset.buildVersion}</footer>
        </div>
        {this.state.currentSubmission && (
          <div className="submission-title">
            <button
              onClick={() => this.incScore()}
              title={
                this.state.currentSubmission.liked ? "You liked this" : "Like"
              }
            >
              {this.state.currentSubmission.liked ? "🖤" : "+♡"}
              {this.state.currentSubmission.data.score}{" "}
            </button>
            {this.state.currentSubmission.data.title}
          </div>
        )}

        </div>
        {this.state.worldMenuOpen && <WorldMenu language={language} storage={worldStorage} close={() => this.closeWorlds()} />}
        {!selfHosted && this.state.submissionMenuOpen && (
          <Menu close={() => this.closeMenu()}>
            <h4>{t("Share your creation with the people! (try using #hashtags)", "分享你的作品（可使用 #标签）！")}</h4>
            <p>
              {t("Please be nice. Users who post hateful or sexually explicit content will be banned.", "请友善交流。发布仇恨或色情内容的用户将被封禁。")}
            </p>
            <img src={this.state.data.dataURL} className="submissionImg" />
            <SignInButton>
              <div style={{ display: "flex" }}>
                <input
                  maxlength="200"
                  placeholder={t("Title", "标题")}
                  onChange={(e) => this.setState({ title: e.target.value })}
                />
                <button
                  disabled={this.state.submitting || this.rateLimited()}
                  onClick={() => this.submit()}
                >
                  {t("Submit", "提交")}
                </button>
              </div>
            </SignInButton>
          </Menu>
        )}
      </React.Fragment>
    );
  }
}

export { sizeMap, Index };
