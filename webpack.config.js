const path = require("path");
const fs = require("fs");
const crypto = require("crypto");
const cssSource = path.resolve(__dirname, "js/styles.css");
const dist = path.resolve(__dirname, "dist");

const CopyWebpackPlugin = require("copy-webpack-plugin");
const WasmPackPlugin = require("@wasm-tool/wasm-pack-plugin");
const HtmlWebpackPlugin = require("html-webpack-plugin");
const { CleanWebpackPlugin } = require("clean-webpack-plugin");

const { GenerateSW } = require("workbox-webpack-plugin");

module.exports = (env, argv) => {
  const isProduction = argv.mode === "production";
  const stylesheet = "styles." + crypto.createHash("sha256").update(fs.readFileSync(cssSource)).digest("hex").slice(0, 16) + ".css";

  const plugins = [
    new CleanWebpackPlugin(),
    new WasmPackPlugin({
      crateDirectory: path.resolve(__dirname, "crate"),
      extraArgs: "--target bundler -- --locked",
    }),
    new CopyWebpackPlugin({
      patterns: [
        { from: cssSource, to: stylesheet },
        "js/styles.css", // Legacy deploy validator; never used by new HTML.
        "manifest.json",
        { from: "assets/*" },
      ],
    }),
    new HtmlWebpackPlugin({
      template: "index.html",
      stylesheet,
      buildVersion: process.env.GITHUB_RUN_NUMBER
        ? "v0.1." + process.env.GITHUB_RUN_NUMBER + " · " + (process.env.GITHUB_SHA || "").slice(0, 7)
        : "v0.1-dev",
      buildCommit: process.env.GITHUB_SHA || "local build",
    }),
  ];

  // Only add service worker in production to avoid watch mode warnings
  if (isProduction) {
    plugins.push(
      new GenerateSW({
        navigateFallback: "index.html",
        runtimeCaching: [
          {
            urlPattern: /\.html$/,
            handler: "StaleWhileRevalidate",
          },
          {
            urlPattern: /\.(?:png|jpg|jpeg|svg)$/,
            handler: "CacheFirst",
            options: {
              cacheName: "images",
              expiration: {
                maxEntries: 300,
              },
            },
          },
        ],
      })
    );
  }

  return {
    entry: "./js/bootstrap.js",
    output: {
      path: dist,
      filename: "[name].[contenthash].js",
      publicPath: "/",
    },
    devServer: {
      static: dist,
      allowedHosts: "all",
      historyApiFallback: true,
    },
    experiments: {
      asyncWebAssembly: true,
    },
    mode: isProduction ? "production" : "development",
    devtool: "source-map",
    plugins,
  module: {
    rules: [
      {
        test: /\.(glsl|frag|vert)$/,
        use: "raw-loader",
        exclude: /node_modules/,
      },
      {
        test: /\.(glsl|frag|vert)$/,
        use: "glslify-loader",
        exclude: /node_modules/,
      },
      {
        test: /\.css$/i,
        use: ["style-loader", "css-loader"],
      },

      {
        test: /\.(js|mjs)$/,
        exclude: /node_modules/,
        use: {
          loader: "babel-loader",
          options: {
            presets: ["@babel/preset-env", "@babel/preset-react"],
            plugins: ["@babel/plugin-syntax-dynamic-import"],
          },
        },
      },
    ],
  },
  };
};
