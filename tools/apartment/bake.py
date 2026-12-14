"""Short-range, two-scale visibility for TEXCOORD_1. No renders or UV packing."""
from array import array
from math import cos, sin, sqrt

from mathutils import Vector
from mathutils.bvhtree import BVHTree


# A mobile assembly only receives its own contact shadows. In particular this
# keeps the slider out of the open shelves and the cup off the empty desk.
FIXED = {
    "Shell", "Door", "WallPlate", "Wardrobe", "Library", "Planters", "Bed",
    "BedCabinet", "GameShelf", "LowTable", "Beanbag0", "Beanbag1", "Rug",
    "Desk", "Tower", "DeskSpeaker", "Wastebasket", "Ceiling",
    "BedroomFloor", "EntryFloor", "BathFloor", "BedShared", "DeskShared", "WardrobeShared",
    "HallShell", "HallFloor", "Roof", "DoorTrim", "EntryShell", "Entrance",
    "Sofa", "MediaUnit", "Television", "Console", "HallRug", "Workbench",
    "Kitchen", "DiningTable", "BathShell", "Bath", "Toilet", "Vanity",
}
SKIP = {
    "Stage", "Sun", "Track", "Liquid", "Stream", "Smoke", "Flame", "Ember",
    "SpeakerRing", "Strip", "CaseLed", "CaseFans", "RemoteThumb", "TaskLiner",
    "ThrowA", "ThrowB", "HallLights", "HallRockers",
    "BathWater", "BathJet", "BathFoam", "DuckA", "DuckB",
}
TRANSPARENT = {"hand", "mist", "liquid", "brew", "net", "glass", "mesh", "glow", "shadow", "flame"}


def build_tree(groups, names):
    points, faces = [], []
    for name in names:
        verts, polygons, tags, _ = groups[name]
        start = len(points)
        points.extend(verts)
        for polygon, (tag, _) in zip(polygons, tags):
            if tag.partition(".")[0] not in TRANSPARENT:
                faces.append(tuple(start+k for k in polygon))
    return BVHTree.FromPolygons(points, faces) if faces else None


def hemisphere(count):
    # Equal weight samples of the cosine-weighted hemisphere, in a fixed order.
    for i in range(count):
        area = (i+.5)/count
        angle = i*2.39996323
        yield Vector((cos(angle)*sqrt(area),sin(angle)*sqrt(area),sqrt(1.-area)))


class Occlusion:
    def __init__(self, groups):
        self.groups = groups
        self.static = build_tree(groups, [name for name in groups if name in FIXED])
        self.seat = build_tree(groups, ["Seat", "Base"])
        self.directions = list(hemisphere(24))

    def write(self, mesh):
        name = mesh.name
        if name in SKIP:
            return
        if name in FIXED or name.endswith("@finish"):
            tree = self.static
        elif "@" in name and name.partition("@")[0] in ("Bed", "Desk", "Wardrobe"):
            # A different frame must not bake the timber frame's silhouette.
            tree = build_tree(self.groups, [name, name.partition("@")[0]+"Shared"])
        elif name in ("Seat", "Base"):
            tree = self.seat
        else:
            tree = build_tree(self.groups, [name])
        if tree is None:
            return
        cast = tree.ray_cast
        cache = {}
        samples = len(self.directions)
        loops = len(mesh.loops)
        indices = array("i",[0])*loops
        mesh.loops.foreach_get("vertex_index",indices)
        normals = array("f",[0.])*(3*loops)
        mesh.corner_normals.foreach_get("vector",normals)
        coords = array("f")
        for k,index in enumerate(indices):
            xyz = tuple(normals[3*k:3*k+3])
            key = (index,xyz)
            if key not in cache:
                n = Vector(xyz)
                if n.length_squared < .25:
                    cache[key] = (1.,0.)
                else:
                    start = mesh.vertices[index].co + n*.00065
                    basis = n.to_track_quat("Z", "Y")
                    narrow = wide = 0.
                    for direction in self.directions:
                        dist = cast(start, basis @ direction, .36)[3]
                        if dist is not None:
                            wide += (1.-dist/.36)**2
                            narrow += max(0.,1.-dist/.044)**2
                    # glTF reverses Blender's UV V axis on export.
                    cache[key] = (1.-narrow/samples, wide/samples)
            coords.extend(cache[key])
        visibility = mesh.uv_layers.new(name="Visibility", do_init=False)
        visibility.data.foreach_set("uv",coords)
        mesh.uv_layers.active_index = 0
        mesh.uv_layers[0].active_render = True
