"use strict";
exports.__esModule = true;
exports.log = void 0;
var wasm_game_of_life_1 = require("wasm-game-of-life");
function log(text) {
    console.log(text);
}
exports.log = log;
var canvas = document.getElementById("game-of-life-canvas");
var minX = document.getElementById("minX");
var minY = document.getElementById("minY");
var maxX = document.getElementById("maxX");
var maxY = document.getElementById("maxY");
function drawFractal() {
    var min_real = parseFloat(minX.value);
    var min_imag = parseFloat(minY.value);
    var max_real = parseFloat(maxX.value);
    var max_imag = parseFloat(maxY.value);
    var upper_left = wasm_game_of_life_1.Complex["new"](min_real, max_imag);
    var bounds = wasm_game_of_life_1.Bounds["new"](upper_left, max_real - min_real, max_imag - min_imag);
    var width = 1024;
    var height = width * bounds.height / bounds.width;
    var ctx = canvas.getContext('2d');
    canvas.height = height;
    canvas.width = width;
    var fractal = (0, wasm_game_of_life_1.generate_mandelbrot)(bounds, width, height);
    var pixels = fractal.get_array();
    var imageData = ctx.getImageData(0, 0, width, height);
    var data = imageData.data;
    for (var i = 0; i < data.length; i++) {
        data[i] = pixels[i];
    }
    ctx.putImageData(imageData, 0, 0);
}
drawFractal();
document.getElementById("submit-params").addEventListener("click", function (event) {
    drawFractal();
});
