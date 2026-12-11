import React from "react";
import { Link } from "react-router-dom";
import * as Sentry from "@sentry/browser";

import * as wasm from "../../crate/pkg/sandtable_bg.wasm";
import { Species } from "../../crate/pkg/sandtable";
const memory = wasm.memory;

import { height, universe, width, reset } from "../index.js";
import { snapshot, pallette } from "../render.js";
import { functions, storage } from "../api.js";
import SignInButton from "./signinButton.js";
import { svgToImageData, rgbaToSpecies } from "../convertSVG";
import { fetchVotedIds } from "../votes.js";

import Menu from "./menu";
import { elementInfo, elementGroups } from "../element-info";

window.species = Species;
let pallette_data = pallette();
const selfHosted = window.location.hostname === "sandspiel.yagu1.us.ci";
const groupNames = { Environment: "自然环境", Life: "生命", Tools: "辅助工具", Classic: "经典元素", Other: "其他" };

const ElementButton = (name, selectedElement, setElement) => {
  const elementID = name === "Wind" ? -1 : Species[name];
  const selected = elementID === selectedElement;
  const color = pallette_data[elementID] || "#cbd5e1";
  return (
    <button
      type="button"
      className={`element-button ${selected ? "selected" : ""}`}
      key={name}
      aria-pressed={selected}
      title={elementInfo[name]?.description || name}
      onClick={() => setElement(elementID)}
    >
      <span className="element-swatch" style={{ backgroundColor: color.replace("0.25", "1") }} />
      <span>{selfHosted ? (elementInfo[name]?.zh || name) : name}</span>
      <span className="element-check" aria-hidden="true">{selected ? "✓" : ""}</span>
    </button>
  );
};

let sizeMap = [1, 3, 7, 19, 39];

class Index extends React.Component {
  constructor(props) {
    super(props);

    this.state = {
      submissionMenuOpen: false,
      paused: false,
      submitting: false,
      size: 2,
      dataURL: {},
      currentSubmission: null,
      selectedElement: Species.Water,
    };
    window.UI = this;
    //if we start in the background, pause;
    if (
      this.props.location.pathname !== "/" &&
      this.props.location.pathname !== "/school"
    ) {
      window.setTimeout(() => this.pause(), 50);
    }

    this.load();
  }

  componentDidMount() {
    if (selfHosted) return;
    this.unregisterAuthObserver = firebase.auth().onAuthStateChanged((user) => {
      if (user && this.state.currentSubmission) {
        this.checkLiked(this.state.currentSubmission.id);
      }
    });
  }

  componentWillUnmount() {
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
  togglePause() {
    window.paused = !this.state.paused;
    this.setState({ paused: !this.state.paused });
  }
  play() {
    window.paused = false;
    this.setState({ paused: false });
  }
  pause() {
    window.paused = true;
    this.setState({ paused: true });
  }

  setSize(event, size) {
    event.preventDefault();
    this.setState({
      size,
    });
  }
  reset() {
    if (window.confirm("Are you sure you want to reset?")) {
      this.play();
      window.location = "#";
      this.setState({ currentSubmission: null });
      reset();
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
    const imgData = await svgToImageData(svgString, width, height);

    const cellsData = new Uint8Array(
      memory.buffer,
      universe.cells(),
      width * height * 4
    );

    reset();
    window.stopboot = true;

    for (let i = 0, len = width * height * 4; i < len; i += 4) {
      const species = rgbaToSpecies(
        imgData.data[i],
        imgData.data[i + 1],
        imgData.data[i + 2],
        imgData.data[i + 3]
      );
      cellsData[i] = species; // should be 0 to 19
      cellsData[i + 1] = Math.floor(100 + Math.random() * 50); // register A
      cellsData[i + 2] = 0; // register B
      cellsData[i + 3] = 0; // clock
    }
    universe.flush_undos();
    universe.push_undo();

    this.pause();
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
                  universe.flush_undos();
                  universe.push_undo();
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

  render() {
    let { size, paused, selectedElement, currentSubmission } = this.state;
    const selectedName = selectedElement === -1 ? "Wind" : Species[selectedElement];
    const info = elementInfo[selectedName];
    const names = ["Wind", ...Object.keys(Species).filter((x) => !Number.isInteger(Number.parseInt(x)))];
    const changeSize = (event) => {
      const next = Number(event.target.value);
      if (next === width) return;
      if (!window.confirm(selfHosted ? "切换地图尺寸将新建或恢复对应尺寸的画布，继续？" : "Changing world size starts a new world. Continue?")) return;
      const url = new URL(window.location.href);
      url.searchParams.set("size", String(next));
      url.hash = "";
      window.location.assign(url.toString());
    };
    let hash =
      currentSubmission && currentSubmission.id
        ? `#${currentSubmission.id}`
        : "";
    return (
      <React.Fragment>
        <div className="game-panel">
        <div className="panel-heading"><strong>Sandspiel</strong><span>{width} × {height}</span></div>
        <div className="panel-scroll">
        <label className="world-size">{selfHosted ? "地图大小" : "World size"} <select value={width} onChange={changeSize}><option value={300}>300 × 300 (classic)</option><option value={450}>450 × 450</option></select></label>
        <div className="game-toolbar" role="group" aria-label="Simulation controls">
        <button
          aria-label={paused ? "Play" : "Pause"}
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
            <button onClick={() => this.upload()}>Upload</button>
            <Link
              to={{
                pathname: "/browse/",
                hash,
              }}
            >
              <button>Browse</button>
            </Link>
          </>
        )}

        <button onClick={() => this.reset()}>{selfHosted ? "重置" : "Reset"}</button>
        <Link
          to={{
            pathname: "/info/",
            hash,
          }}
        >
          <button>{selfHosted ? "说明" : "Info"}</button>
        </Link>

        </div>
        {!selfHosted && width !== 300 && <p className="world-note">Original online sharing is available in classic size.</p>}
        <div className="brush-controls" role="group" aria-label="Brush size and undo">
        <span className="sizes">
          {sizeMap.map((v, i) => (
            <button
              key={i}
              aria-label={`Brush size ${v}`}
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
        </span>
        <button
          onClick={() => {
            reset();
            universe.pop_undo();
          }}
          aria-label="Undo"
          style={{ fontSize: 27 }}
        >
          ↜
        </button>
        </div>
        <div className="element-palette">
          {[...elementGroups, "Other"].map((group) => {
            const members = names.filter((name) => (elementInfo[name]?.category || "Other") === group);
            if (!members.length) return null;
            return (
              <section className="element-group" key={group} aria-label={group}>
                <h3>{selfHosted ? groupNames[group] : group}</h3>
                <div className="element-grid">
                  {members.map((name) => ElementButton(name, selectedElement, (id) => this.setState({ selectedElement: id })))}
                </div>
              </section>
            );
          })}
        </div>
        </div>
        <section className="element-description" aria-live="polite" aria-atomic="true">
          <span className="description-label">Selected element · 当前元素</span>
          <h3>{selectedName}{info ? ` · ${info.zh}` : ""}</h3>
          <p>{info?.description || "No description available yet."}</p>
          {info && <p lang="zh-CN" className="element-detail">{info.detail}</p>}
        </section>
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
        {this.state.submissionMenuOpen && (
          <Menu close={() => this.closeMenu()}>
            <h4>Share your creation with the people! (try using #hashtags)</h4>
            <p>
              Please be nice. Users who post hateful or sexually explicit
              content will be banned.
            </p>
            <img src={this.state.data.dataURL} className="submissionImg" />
            <SignInButton>
              <div style={{ display: "flex" }}>
                <input
                  maxlength="200"
                  placeholder="Title"
                  onChange={(e) => this.setState({ title: e.target.value })}
                />
                <button
                  disabled={this.state.submitting || this.rateLimited()}
                  onClick={() => this.submit()}
                >
                  Submit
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
