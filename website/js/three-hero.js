// Mandala hero — three.js rotating rings
(function () {
  const canvas = document.getElementById("hero-canvas");
  if (!canvas || typeof THREE === "undefined") return;

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(45, window.innerWidth / window.innerHeight, 0.1, 100);
  camera.position.z = 6;

  const renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.setSize(window.innerWidth, window.innerHeight);
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));

  const group = new THREE.Group();
  scene.add(group);

  // rings
  const ringMat = new THREE.LineBasicMaterial({ color: 0xd8b26a, transparent: true, opacity: 0.55 });
  for (let i = 0; i < 4; i++) {
    const r = 1.2 + i * 0.55;
    const geo = new THREE.RingGeometry(r, r + 0.006, 96);
    const line = new THREE.LineSegments(new THREE.EdgesGeometry(geo), ringMat);
    line.rotation.x = Math.PI / 2 + i * 0.15;
    line.rotation.y = i * 0.4;
    group.add(line);
  }

  // particles
  const pCount = 600;
  const positions = new Float32Array(pCount * 3);
  for (let i = 0; i < pCount; i++) {
    const radius = 1.0 + Math.random() * 2.6;
    const theta = Math.random() * Math.PI * 2;
    const phi = Math.acos(2 * Math.random() - 1);
    positions[i * 3] = radius * Math.sin(phi) * Math.cos(theta);
    positions[i * 3 + 1] = radius * Math.sin(phi) * Math.sin(theta);
    positions[i * 3 + 2] = radius * Math.cos(phi);
  }
  const pGeo = new THREE.BufferGeometry();
  pGeo.setAttribute("position", new THREE.BufferAttribute(positions, 3));
  const pMat = new THREE.PointsMaterial({ color: 0xd8b26a, size: 0.02, transparent: true, opacity: 0.7 });
  const points = new THREE.Points(pGeo, pMat);
  group.add(points);

  // central dot
  const dot = new THREE.Mesh(new THREE.SphereGeometry(0.08, 24, 24), new THREE.MeshBasicMaterial({ color: 0xd8b26a }));
  group.add(dot);

  let mx = 0, my = 0;
  window.addEventListener("mousemove", (e) => {
    mx = (e.clientX / window.innerWidth - 0.5) * 0.6;
    my = (e.clientY / window.innerHeight - 0.5) * 0.6;
  });

  function animate() {
    requestAnimationFrame(animate);
    group.rotation.y += 0.003;
    group.rotation.x += (my - group.rotation.x) * 0.05;
    group.rotation.y += (mx - group.rotation.y) * 0.05;
    points.rotation.y -= 0.001;
    renderer.render(scene, camera);
  }
  animate();

  window.addEventListener("resize", () => {
    camera.aspect = window.innerWidth / window.innerHeight;
    camera.updateProjectionMatrix();
    renderer.setSize(window.innerWidth, window.innerHeight);
  });
})();