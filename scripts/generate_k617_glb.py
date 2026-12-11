"""
Blender 5.3 procedural generator for the Redragon K617 Fizz 60% ANSI keyboard.
Outputs:
  - scripts/k617_fizz.blend (editable Blender source)
  - static/models/k617.glb  (optimized GLB asset for Three.js GLTFLoader)

Run:
  "C:/Program Files/Blender Foundation/Blender 5.3/blender.exe" --background --python scripts/generate_k617_glb.py
"""

import json
import math
import os
import bpy
import bmesh
from mathutils import Matrix, Vector

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
LAYOUT_PATH = os.path.join(REPO_ROOT, "src-tauri", "layouts", "k617.json")
BLEND_OUT = os.path.join(REPO_ROOT, "scripts", "k617_fizz.blend")
GLB_OUT = os.path.join(REPO_ROOT, "static", "models", "k617.glb")

# Standard 60% ANSI unit widths (15.0u total width x 5.0u total depth)
ANSI_WIDTHS = {
    "Backspace": 2.0,
    "Tab": 1.5,
    "\\": 1.5,
    "Backslash": 1.5,
    "CapsLock": 1.75,
    "Enter": 2.25,
    "LShift": 2.25,
    "RShift": 2.75,
    "LCtrl": 1.25,
    "LWin": 1.25,
    "LAlt": 1.25,
    "Space": 6.25,
    "RAlt": 1.25,
    "Fn": 1.25,
    "App": 1.25,
    "RCtrl": 1.25,
}

# OEM row profile parameters (in 1u = 19.05mm normalized units)
ROW_HEIGHTS = [0.48, 0.42, 0.37, 0.39, 0.42]
ROW_TILTS = [0.115, 0.05, 0.0, -0.05, -0.075]  # radians around X axis

KEY_GAP = 0.065
PLATE_Y = 0.0
TOTAL_W = 15.0
TOTAL_D = 5.0


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def get_or_create_material(name, base_color, roughness=0.5, metallic=0.0, transmission=0.0, emission=(0, 0, 0), emission_strength=0.0):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = (*base_color, 1.0)
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
        if "Transmission Weight" in bsdf.inputs:
            bsdf.inputs["Transmission Weight"].default_value = transmission
        if "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        if "Emission Strength" in bsdf.inputs:
            bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def load_ansi_keys():
    with open(LAYOUT_PATH, "r", encoding="utf-8") as f:
        data = json.load(f)
    ansi_layout = next(x for x in data["layouts"] if x["id"] == "ansi")
    keys = ansi_layout["keys"]

    # Group into 5 rows by y0
    rows = [[] for _ in range(5)]
    for k in keys:
        y0 = k["rects"][0][1]
        if y0 < 30:
            r = 0
        elif y0 < 70:
            r = 1
        elif y0 < 105:
            r = 2
        elif y0 < 140:
            r = 3
        else:
            r = 4
        rows[r].append(k)

    placed = []
    idx_map = {k["ansi"]: i for i, k in enumerate(keys)}
    for r_idx, row_keys in enumerate(rows):
        row_keys.sort(key=lambda k: k["rects"][0][0])
        cursor_x = -TOTAL_W / 2.0
        # Row Z in Three.js Y-up space (row 0 at back -Z, row 4 at front +Z)
        center_z = -TOTAL_D / 2.0 + r_idx + 0.5
        for k in row_keys:
            ansi_id = k["ansi"]
            u_w = ANSI_WIDTHS.get(ansi_id, 1.0)
            center_x = cursor_x + u_w / 2.0
            cursor_x += u_w
            placed.append({
                "idx": idx_map[ansi_id],
                "ansi": ansi_id,
                "name": k.get("name", ansi_id),
                "row": r_idx,
                "u_w": u_w,
                "x": center_x,
                "z": center_z,
            })
    return placed


def make_bevelled_box(name, size_x, size_y, size_z, location, bevel_width=0.04, segments=3, mat=None):
    mesh = bpy.data.meshes.new(name + "_Mesh")
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)

    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(size_x, size_y, size_z), verts=bm.verts)
    bmesh.ops.bevel(
        bm,
        geom=bm.edges[:],
        offset=bevel_width,
        segments=segments,
        affect="EDGES",
        clamp_overlap=True,
    )
    bm.normal_update()
    bm.to_mesh(mesh)
    bm.free()

    for p in mesh.polygons:
        p.use_smooth = True

    obj.location = location
    if mat:
        obj.data.materials.append(mat)
    return obj


def make_chassis_frame(mat_top, mat_bottom, mat_pcb, mat_plate, mat_usb):
    # Note: We build in Blender (X, Y=depth, Z=height) so that glTF export with export_yup=True
    # maps Blender (X, Y, Z) -> Three.js (X, Z, -Y).
    # Wait: let's keep coordinates super clean by building directly in Three.js-oriented coordinates
    # after export: in Blender, X = right, Y = -Z (so front of keyboard is -Y, back is +Y), Z = up!
    # Let's verify: glTF export_yup=True converts (X, Y, Z)_blender -> (X, Z, -Y)_gltf.
    # So Blender +Y becomes glTF -Z (back of keyboard), Blender -Y becomes glTF +Z (front of keyboard),
    # and Blender +Z becomes glTF +Y (up)!

    outer_w = TOTAL_W + 0.56
    outer_d = TOTAL_D + 0.56
    inner_w = TOTAL_W + 0.06
    inner_d = TOTAL_D + 0.06

    # 1. Switch Plate (solid plate underneath keys)
    make_bevelled_box(
        "Switch_Plate",
        inner_w + 0.08,
        inner_d + 0.08,
        0.08,
        (0.0, 0.0, -0.06),
        bevel_width=0.015,
        segments=2,
        mat=mat_plate,
    )

    # 1b. Internal PCB layer (FR-4 dark matte board between Switch_Plate and Chassis_Bottom)
    make_bevelled_box(
        "PCB",
        inner_w + 0.02,
        inner_d + 0.02,
        0.05,
        (0.0, 0.0, -0.135),
        bevel_width=0.01,
        segments=2,
        mat=mat_pcb,
    )

    # 2. Chassis Bottom (slim tapered lower body)
    mesh_b = bpy.data.meshes.new("Chassis_Bottom_Mesh")
    obj_b = bpy.data.objects.new("Chassis_Bottom", mesh_b)
    bpy.context.collection.objects.link(obj_b)
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(outer_w, outer_d, 0.34), verts=bm.verts)
    # Taper bottom edges slightly inward for sleek K617 silhouette
    for v in bm.verts:
        if v.co.z < 0:
            v.co.x *= 0.975
            v.co.y *= 0.96
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.07, segments=3, affect="EDGES", clamp_overlap=True)
    bm.normal_update()
    bm.to_mesh(mesh_b)
    bm.free()
    for p in mesh_b.polygons:
        p.use_smooth = True
    obj_b.location = (0.0, 0.0, -0.24)
    obj_b.data.materials.append(mat_bottom)

    # 3. Chassis Top Frame (4 slim bezel rails around the 60% keybed)
    rail_w = (outer_w - inner_w) / 2.0
    rail_d = (outer_d - inner_d) / 2.0
    frame_h = 0.28
    frame_z = -0.02

    # Build a single unified frame mesh with boolean-free extruded border
    mesh_t = bpy.data.meshes.new("Chassis_Top_Mesh")
    obj_t = bpy.data.objects.new("Chassis_Top", mesh_t)
    bpy.context.collection.objects.link(obj_t)
    bm = bmesh.new()

    hw_o, hd_o = outer_w / 2.0, outer_d / 2.0
    hw_i, hd_i = inner_w / 2.0, inner_d / 2.0

    # Create 4 corner-connected quads for top and bottom of frame
    def add_ring(z_val, shrink=0.0):
        xo, yo = hw_o - shrink, hd_o - shrink
        xi, yi = hw_i, hd_i
        vo = [
            bm.verts.new((-xo, -yo, z_val)),
            bm.verts.new((xo, -yo, z_val)),
            bm.verts.new((xo, yo, z_val)),
            bm.verts.new((-xo, yo, z_val)),
        ]
        vi = [
            bm.verts.new((-xi, -yi, z_val)),
            bm.verts.new((xi, -yi, z_val)),
            bm.verts.new((xi, yi, z_val)),
            bm.verts.new((-xi, yi, z_val)),
        ]
        return vo, vi

    vo_b, vi_b = add_ring(-frame_h / 2.0, shrink=0.0)
    vo_t, vi_t = add_ring(frame_h / 2.0, shrink=0.03)

    for i in range(4):
        j = (i + 1) % 4
        # Top face
        bm.faces.new((vo_t[i], vo_t[j], vi_t[j], vi_t[i]))
        # Bottom face
        bm.faces.new((vi_b[i], vi_b[j], vo_b[j], vo_b[i]))
        # Outer wall
        bm.faces.new((vo_b[i], vo_b[j], vo_t[j], vo_t[i]))
        # Inner wall
        bm.faces.new((vi_t[i], vi_t[j], vi_b[j], vi_b[i]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.035, segments=3, affect="EDGES", clamp_overlap=True)
    bm.normal_update()
    bm.to_mesh(mesh_t)
    bm.free()
    for p in mesh_t.polygons:
        p.use_smooth = True
    obj_t.location = (0.0, 0.0, frame_z)
    obj_t.data.materials.append(mat_top)

    # 4. Left-rear USB-C port bezel (signature K617 Fizz side detail)
    make_bevelled_box(
        "USB_Port",
        0.10,
        0.52,
        0.16,
        (-outer_w / 2.0 - 0.01, outer_d / 2.0 - 0.72, -0.18),
        bevel_width=0.02,
        segments=2,
        mat=mat_usb,
    )


def make_sculpted_keycap(key_idx, ansi_id, u_w, row, x_pos, z_pos, mat_cap, mat_switch, mat_diffuser, mat_stab):
    tag = f"{key_idx:02d}"
    base_w = u_w - KEY_GAP
    base_d = 1.0 - KEY_GAP
    h = ROW_HEIGHTS[row]
    tilt = ROW_TILTS[row]
    is_space = ansi_id == "Space"

    # Blender Y is -Z_threejs
    bl_x = x_pos
    bl_y = -z_pos

    # 1. Sculpted OEM Keycap
    mesh = bpy.data.meshes.new(f"Key_{tag}_Mesh")
    obj = bpy.data.objects.new(f"Key_{tag}", mesh)
    bpy.context.collection.objects.link(obj)

    bm = bmesh.new()
    # Subdivided grid box so concave dish is smooth
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(base_w, base_d, h), verts=bm.verts)

    # Subdivide top edges along X so cylindrical dish curves smoothly
    top_edges = [e for e in bm.edges if all(v.co.z > 0 for v in e.verts)]
    bmesh.ops.subdivide_edges(bm, edges=top_edges, cuts=4, use_grid_fill=True)

    # Taper top vertices & apply row tilt + finger dish
    taper_x = (base_w - 0.22) / base_w if is_space else (base_w - 0.22) / base_w
    taper_y = 0.76
    for v in bm.verts:
        if v.co.z > 0:
            v.co.x *= taper_x
            v.co.y = v.co.y * taper_y + 0.025  # shift slightly toward back (-Z / +Y)
            # Ergonomic row tilt (note: in Blender +Y is back, so tilt rotates around X)
            v.co.z += v.co.y * math.sin(tilt) * 0.55
            nx = v.co.x / max(0.25, (base_w * taper_x) / 2.0)
            ny = v.co.y / max(0.25, (base_d * taper_y) / 2.0)
            if is_space:
                v.co.z += 0.022 * (1.0 - min(1.0, ny * ny))
            else:
                v.co.z -= 0.026 * (1.0 - min(1.0, nx * nx))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.042, segments=3, affect="EDGES", clamp_overlap=True)
    bm.normal_update()
    bm.to_mesh(mesh)
    bm.free()

    for p in mesh.polygons:
        p.use_smooth = True

    obj.location = (bl_x, bl_y, 0.14 + h / 2.0)
    obj.data.materials.append(mat_cap)

    # 2. Translucent Mechanical Switch Housing (always 1u switch footprint, centered!)
    sw_obj = make_bevelled_box(
        f"Switch_{tag}",
        0.52,
        0.52,
        0.16,
        (bl_x, bl_y, 0.07),
        bevel_width=0.02,
        segments=2,
        mat=mat_switch,
    )

    # 3. Subtle Underside Plate Diffuser (clamped to 1.05u max even on Spacebar!)
    diff_w = min(1.15, base_w * 0.92)
    diff_d = 0.92
    mesh_d = bpy.data.meshes.new(f"Diffuser_{tag}_Mesh")
    obj_d = bpy.data.objects.new(f"Diffuser_{tag}", mesh_d)
    bpy.context.collection.objects.link(obj_d)
    bm_d = bmesh.new()
    bmesh.ops.create_grid(bm_d, x_segments=1, y_segments=1, size=0.5)
    bmesh.ops.scale(bm_d, vec=(diff_w, diff_d, 1.0), verts=bm_d.verts)
    bm_d.normal_update()
    bm_d.to_mesh(mesh_d)
    bm_d.free()
    # Add planar UV for radial glow texture
    uv_layer = mesh_d.uv_layers.new(name="UVMap")
    for poly in mesh_d.polygons:
        for li in poly.loop_indices:
            v = mesh_d.vertices[mesh_d.loops[li].vertex_index].co
            uv_layer.data[li].uv = (v.x / diff_w + 0.5, v.y / diff_d + 0.5)
    obj_d.location = (bl_x, bl_y, -0.012)
    obj_d.data.materials.append(mat_diffuser)

    # 4. Plate-mounted Stabilizers for >= 2u keys (Backspace, Enter, LShift, RShift, Space)
    if u_w >= 2.0:
        stab_span = 2.0 if ansi_id == "Space" else (0.62 if u_w <= 2.25 else 0.72)
        for side_idx, sx in enumerate((-stab_span, stab_span)):
            make_bevelled_box(
                f"Stab_{tag}_{side_idx}",
                0.24,
                0.38,
                0.15,
                (bl_x + sx, bl_y, 0.055),
                bevel_width=0.015,
                segments=2,
                mat=mat_stab,
            )
        make_bevelled_box(
            f"StabWire_{tag}",
            stab_span * 2.0,
            0.05,
            0.04,
            (bl_x, bl_y + 0.16, 0.01),
            bevel_width=0.008,
            segments=2,
            mat=mat_stab,
        )

    return obj, sw_obj, obj_d


def main():
    clear_scene()

    mat_top = get_or_create_material("Mat_Chassis_Top", (0.09, 0.095, 0.12), roughness=0.45)
    mat_bottom = get_or_create_material("Mat_Chassis_Bottom", (0.06, 0.065, 0.08), roughness=0.52)
    mat_pcb = get_or_create_material("Mat_PCB", (0.04, 0.065, 0.055), roughness=0.62, metallic=0.08)
    mat_plate = get_or_create_material("Mat_Switch_Plate", (0.07, 0.075, 0.095), roughness=0.38, metallic=0.25)
    mat_usb = get_or_create_material("Mat_USB_Metal", (0.55, 0.58, 0.62), roughness=0.25, metallic=0.85)
    mat_cap = get_or_create_material("Mat_Keycap", (0.13, 0.14, 0.17), roughness=0.52)
    mat_switch = get_or_create_material("Mat_Switch", (0.2, 0.22, 0.28), roughness=0.22, transmission=0.25)
    mat_diffuser = get_or_create_material("Mat_Diffuser", (1.0, 1.0, 1.0), roughness=0.8, emission=(1.0, 1.0, 1.0), emission_strength=1.0)
    mat_stab = get_or_create_material("Mat_Stabilizer", (0.16, 0.17, 0.20), roughness=0.42, metallic=0.1)

    make_chassis_frame(mat_top, mat_bottom, mat_pcb, mat_plate, mat_usb)

    keys = load_ansi_keys()
    print(f"Building {len(keys)} sculpted K617 ANSI keys in Blender...")
    for k in keys:
        make_sculpted_keycap(
            k["idx"],
            k["ansi"],
            k["u_w"],
            k["row"],
            k["x"],
            k["z"],
            mat_cap,
            mat_switch,
            mat_diffuser,
            mat_stab,
        )

    os.makedirs(os.path.dirname(GLB_OUT), exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=BLEND_OUT)
    bpy.ops.export_scene.gltf(
        filepath=GLB_OUT,
        export_format="GLB",
        export_yup=True,
        export_normals=True,
        export_texcoords=True,
        export_materials="EXPORT",
        export_apply=True,
    )
    print(f"Saved {BLEND_OUT} and exported {GLB_OUT} ({os.path.getsize(GLB_OUT)} bytes)")


if __name__ == "__main__":
    main()
